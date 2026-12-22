## Run from a Godot 4 project with a phase planner. See porting.md.
## Compares exported parts with packed sheets and asks the game's own planner for the clock.
extends SceneTree

func read_json(path: String) -> Dictionary:
	var data = JSON.parse_string(FileAccess.get_file_as_string(path))
	return data if data is Dictionary else {}

# Bounds relative to the packed pivot, including a separate ground layer if the importer split one off.
func bounds(entry: Dictionary, row: int, f: int, image: Image) -> Rect2:
	var cell := Vector2i(entry.cell[0], entry.cell[1])
	var cols := int(entry.get("wrap_cols", 0))
	var at := Vector2i(f % cols, f / cols) if cols > 0 else Vector2i(f, row)
	var rect := Rect2(image.get_region(Rect2i(at * cell, cell)).get_used_rect())
	rect.position -= Vector2(entry.pivot[0], entry.pivot[1])
	return rect

func inspect_part(path: String, root: String, key: String, part: Dictionary, entry: Dictionary, back: Dictionary, errors: Array) -> void:
	for field in ["frames", "fps", "loop", "delay", "beats", "field_at", "contact", "travel", "lead_s"]:
		if part.has(field) and part[field] != entry.get(field):
			errors.append("%s.%s draft %s, packed %s" % [key, field, part[field], entry.get(field)])
	if part.get("anchor") in ["caster", "target"] and part.anchor != entry.get("anchor"):
		errors.append("%s.anchor draft %s, packed %s" % [key, part.anchor, entry.get("anchor")])
	var file := String(part.get("json", String(part.get("sheet", "")).get_basename() + ".json"))
	var src := read_json(path.get_base_dir().path_join(file))
	var meta: Dictionary = src.get("meta", {}).get("beanfx", {})
	if meta.is_empty() or not entry.has("pivot") or not entry.has("cell"):
		errors.append(key + ": missing sheet geometry")
		return
	var rows := int(entry.get("rows", 1))
	if rows != int(meta.get("rows", 1)) or (rows > 1 and int(entry.get("angles", 16)) != rows):
		errors.append(key + ": heading rows differ")
		return
	if float(entry.get("density", 1)) != float(meta.get("density", 1)):
		errors.append(key + ": density differs")
	# Compare the last pose on every heading after trimming. A pivot outside a trimmed cell is legal.
	if int(meta.frames) != int(entry.frames) or not meta.has("color") or not entry.has("file") or src.frames.size() != rows * int(meta.frames):
		errors.append(key + ": expected matching single-page colour sheets")
		return
	var raw := Image.load_from_file(path.get_base_dir().path_join(meta.color))
	var packed := Image.load_from_file(root.path_join(entry.file))
	if raw == null or packed == null or raw.is_empty() or packed.is_empty():
		errors.append(key + ": missing texture")
		return
	var back_image := Image.load_from_file(root.path_join(back.file)) if not back.is_empty() else null
	var f := int(entry.frames) - 1
	for row in rows:
		var r: Dictionary = src.frames[row * int(meta.frames) + f].frame
		var before := Rect2(raw.get_region(Rect2i(r.x, r.y, r.w, r.h)).get_used_rect())
		before.position -= Vector2(meta.pivot[0], meta.pivot[1])
		var after := bounds(entry, row, f, packed)
		if back_image:
			var floor_rect := bounds(back, row, f, back_image)
			if floor_rect.has_area():
				after = after.merge(floor_rect) if after.has_area() else floor_rect
		if before.has_area() and after.has_area():
			if before.position.distance_to(after.position) > 0.01:
				errors.append("%s heading %d: visible bounds moved %s sheet px" % [key, row, after.position-before.position])
		elif before.has_area() != after.has_area():
			errors.append("%s heading %d: visibility changed" % [key, row])

func audit(path: String, root: String, sheets: Dictionary, catalog: Dictionary, rules: Script) -> Dictionary:
	var b: Dictionary = read_json(path).get("meta", {}).get("beanfx", {})
	var id := String(b.get("name", path.get_file().get_basename()))
	var errors := []
	var parts := {}
	var report := {"id": id, "errors": errors}
	if float(b.get("fps", 0)) <= 0:
		errors.append("invalid draft or missing preview fps")
		return report
	var row: Dictionary = catalog.get(id, {})
	for group in catalog.values():
		if row.is_empty() and group is Dictionary and group.get(id) is Dictionary:
			row = group[id]
	var hold := -1.0
	var field_s := 0.0
	for phase in row.get("phases", []):
		if phase.t == "windup" and hold < 0:
			hold = float(phase.get("charge", -1))
		if phase.t == "field" and field_s == 0:
			field_s = float(phase.get("s", 0))
	for key in b.get("parts", {}):
		var entry: Dictionary = sheets.get("bf_%s_%s" % [id, key], {})
		if entry.is_empty():
			errors.append("missing packed " + key)
			continue
		parts[key] = entry
		inspect_part(path, root, key, b.parts[key], entry, sheets.get(entry.get("back", ""), {}), errors)
	if hold < 0 or not parts.has("fall") or not parts.has("impact"):
		errors.append("expected a phased cast with windup.charge and packed fall and impact parts")
		return report
	var plan: Dictionary = rules.v2_plan(parts, hold, field_s)
	report.charge = hold
	report.windup_frames = roundi(hold * float(b.fps))
	report.impact_t = plan.impact_t
	report.stages = []
	for stage in plan.parts:
		var p: Dictionary = parts[stage.part]
		report.stages.append({"part": stage.part, "start": stage.start, "duration": stage.life,
			"anchor": p.get("anchor"), "layer": p.get("layer"), "pivot": p.pivot, "density": p.get("density", 1)})
	report.beats = plan.beats
	var tolerance := 0.5 / float(b.fps) + 0.0001
	var windup: Array = b.get("states", {}).get("windup", [])
	if windup.size() != 2:
		errors.append("missing preview windup range")
	else:
		var release := (float(windup[1]) + 1) / float(b.fps)
		if absf(release - hold) > tolerance:
			errors.append("release %.4f s in preview, %.4f s in game" % [release, hold])
	var hits: Array = b.get("act", {}).get("hits", [])
	if plan.beats.is_empty() or hits.is_empty():
		errors.append("missing first contact in preview or game plan")
	else:
		var preview := float(hits[0].frame) / float(b.fps)
		report.preview_hit = preview
		report.hit_delta_ms = roundi(1000 * (preview - plan.beats[0].t))
		if absf(preview - plan.beats[0].t) > tolerance:
			errors.append("first hit %.4f s in preview, %.4f s in game" % [preview, plan.beats[0].t])
	return report

func _initialize() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() < 4:
		printerr("usage: -- manifest.json catalog.json planner.gd draft.json [draft.json ...]")
		quit(2)
		return
	var sheets: Dictionary = read_json(args[0]).get("sheets", {})
	var catalog := read_json(args[1])
	var rules := load(args[2]) as Script
	if sheets.is_empty() or catalog.is_empty() or not rules or not rules.has_method("v2_plan"):
		printerr("expected packed sheets, a skill catalog and a planner with v2_plan")
		quit(2)
		return
	var failed := false
	for i in range(3, args.size()):
		var report := audit(args[i], args[0].get_base_dir(), sheets, catalog, rules)
		print(JSON.stringify(report))
		failed = failed or not report.errors.is_empty()
	quit(1 if failed else 0)
