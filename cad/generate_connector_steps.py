import json
import math
import os
import shutil
import FreeCAD
import Part
from FreeCAD import Vector

ROOT = r"C:/Users/Panna/.gemini/antigravity/scratch/Frame1-S1-Studio"
MASTER_STEP = os.path.join(ROOT, "cad", "profile", "Frame1-S1.step")
PARTS_DIR = os.path.join(ROOT, "cad", "parts")
WEB_STEP_DIR = os.path.join(ROOT, "web", "public", "cad", "step")
os.makedirs(PARTS_DIR, exist_ok=True)
os.makedirs(WEB_STEP_DIR, exist_ok=True)


def make_rounded_rect_face(w, h, r, z=0.0):
    hw, hh = w * 0.5, h * 0.5
    s2 = math.sqrt(2.0) * 0.5
    c_off_x, c_off_y = hw - r, hh - r
    # 8-segment CCW loop: 4 lines + 4 quarter arcs
    p1 = Vector(c_off_x, hh, z)
    p2 = Vector(-c_off_x, hh, z)
    p3 = Vector(-hw, c_off_y, z)
    p4 = Vector(-hw, -c_off_y, z)
    p5 = Vector(-c_off_x, -hh, z)
    p6 = Vector(c_off_x, -hh, z)
    p7 = Vector(hw, -c_off_y, z)
    p8 = Vector(hw, c_off_y, z)

    m_tl = Vector(-c_off_x - r * s2, c_off_y + r * s2, z)
    m_bl = Vector(-c_off_x - r * s2, -c_off_y - r * s2, z)
    m_br = Vector(c_off_x + r * s2, -c_off_y - r * s2, z)
    m_tr = Vector(c_off_x + r * s2, c_off_y + r * s2, z)

    edges = [
        Part.makeLine(p1, p2),
        Part.Arc(p2, m_tl, p3).toShape(),
        Part.makeLine(p3, p4),
        Part.Arc(p4, m_bl, p5).toShape(),
        Part.makeLine(p5, p6),
        Part.Arc(p6, m_br, p7).toShape(),
        Part.makeLine(p7, p8),
        Part.Arc(p8, m_tr, p1).toShape(),
    ]
    wire = Part.Wire(edges)
    return Part.Face(wire)


def make_diamond_prism(across_flats, length, z0=0.0):
    v = across_flats / math.sqrt(2.0)
    pts = [
        Vector(0.0, v, z0),
        Vector(v, 0.0, z0),
        Vector(0.0, -v, z0),
        Vector(-v, 0.0, z0),
        Vector(0.0, v, z0),
    ]
    wire = Part.makePolygon(pts)
    face = Part.Face(wire)
    return face.extrude(Vector(0.0, 0.0, length))


def export_and_validate(name, shape):
    out_path = os.path.join(PARTS_DIR, f"{name}.step")
    shape.exportStep(out_path)
    web_path = os.path.join(WEB_STEP_DIR, f"{name}.step")
    shutil.copy2(out_path, web_path)

    reloaded = Part.read(out_path)
    check_errs = []
    try:
        reloaded.check(True)
    except Exception as exc:
        check_errs.append(str(exc))

    bb = reloaded.BoundBox
    return {
        "name": name,
        "step_path": out_path,
        "web_step_path": web_path,
        "is_valid": bool(reloaded.isValid()),
        "is_closed": bool(reloaded.isClosed()),
        "check_errors": check_errs,
        "volume_mm3": round(float(reloaded.Volume), 4),
        "faces": len(reloaded.Faces),
        "bbox_mm": [
            round(float(bb.XLength), 4),
            round(float(bb.YLength), 4),
            round(float(bb.ZLength), 4),
        ],
    }


results = []

# 1. profile_beam (200 mm extrusion from master Frame1-S1.step)
master = Part.read(MASTER_STEP)
f0 = None
for f in master.Faces:
    if "Plane" in f.Surface.TypeId:
        n = f.normalAt(0.5, 0.5)
        if abs(abs(n.z) - 1.0) < 1e-4 and abs(f.CenterOfMass.z) < 1e-3:
            f0 = f
            break
beam_200 = f0.extrude(Vector(0.0, 0.0, 200.0))
results.append(export_and_validate("profile_beam", beam_200))

# 2. corner_l_90 (38x38x18 mm 90-deg L-corner gusset with 3.85 mm T-slot ribs & M3 holes)
leg_x = Part.makeBox(38.0, 18.0, 4.5, Vector(0.0, -9.0, 0.0))
leg_z = Part.makeBox(4.5, 18.0, 38.0, Vector(0.0, -9.0, 0.0))
tri_pts = [Vector(4.5, 0.0, 4.5), Vector(30.0, 0.0, 4.5), Vector(4.5, 0.0, 30.0), Vector(4.5, 0.0, 4.5)]
tri_face = Part.Face(Part.makePolygon(tri_pts))
rib_a = tri_face.extrude(Vector(0.0, 3.2, 0.0))
rib_a.translate(Vector(0.0, 4.8, 0.0))
rib_b = tri_face.extrude(Vector(0.0, 3.2, 0.0))
rib_b.translate(Vector(0.0, -8.0, 0.0))
slot_rib_x = Part.makeBox(24.0, 3.85, 2.4, Vector(10.0, -1.925, -2.4))
slot_rib_z = Part.makeBox(2.4, 3.85, 24.0, Vector(-2.4, -1.925, 10.0))
l_solid = leg_x.fuse([leg_z, rib_a, rib_b, slot_rib_x, slot_rib_z])
hole_x = Part.makeCylinder(1.6, 12.0, Vector(26.0, 0.0, -4.0), Vector(0.0, 0.0, 1.0))
hole_z = Part.makeCylinder(1.6, 12.0, Vector(-4.0, 0.0, 26.0), Vector(1.0, 0.0, 0.0))
l_solid = l_solid.cut([hole_x, hole_z])
results.append(export_and_validate("corner_l_90", l_solid))

# 3. corner_cube_3way (20x20x20 R5 hub + 3 orthogonal 45-deg keyed diamond tenons)
hub = make_rounded_rect_face(20.0, 20.0, 5.0, z=-10.0).extrude(Vector(0.0, 0.0, 20.0))
tenon_z = make_diamond_prism(3.852, 10.5, z0=9.5)
tenon_x = tenon_z.copy()
tenon_x.rotate(Vector(0, 0, 0), Vector(0, 1, 0), 90.0)
tenon_y = tenon_z.copy()
tenon_y.rotate(Vector(0, 0, 0), Vector(1, 0, 0), -90.0)
cube_3way = hub.fuse([tenon_z, tenon_x, tenon_y])
results.append(export_and_validate("corner_cube_3way", cube_3way))

# 4. joiner_inline_t (3-way T-joiner & inline variant)
flange_main = Part.makeBox(48.0, 5.85, 1.85, Vector(-24.0, -2.925, 0.0))
neck_main = Part.makeBox(48.0, 3.85, 2.6, Vector(-24.0, -1.925, 1.85))
flange_stem = Part.makeBox(5.85, 26.0, 1.85, Vector(-2.925, 0.0, 0.0))
neck_stem = Part.makeBox(3.85, 26.0, 2.6, Vector(-1.925, 0.0, 1.85))
t_joiner = flange_main.fuse([neck_main, flange_stem, neck_stem])
h1 = Part.makeCylinder(1.6, 8.0, Vector(-14.0, 0.0, -1.0), Vector(0, 0, 1))
h2 = Part.makeCylinder(1.6, 8.0, Vector(14.0, 0.0, -1.0), Vector(0, 0, 1))
h3 = Part.makeCylinder(1.6, 8.0, Vector(0.0, 16.0, -1.0), Vector(0, 0, 1))
t_joiner = t_joiner.cut([h1, h2, h3])
results.append(export_and_validate("joiner_inline_t", t_joiner))

inline_joiner = flange_main.fuse([neck_main]).cut([h1, h2])
results.append(export_and_validate("joiner_inline", inline_joiner))

# 5. tnut_narrow (M3 default + M4 variant)
tn_flange = make_rounded_rect_face(10.0, 5.85, 0.5, z=0.0).extrude(Vector(0.0, 0.0, 1.85))
tn_neck = Part.makeBox(6.8, 3.85, 2.6, Vector(-3.4, -1.925, 1.85))
tn_base = tn_flange.fuse([tn_neck])
tn_m3 = tn_base.cut(Part.makeCylinder(1.6, 8.0, Vector(0, 0, -1.0), Vector(0, 0, 1)))
results.append(export_and_validate("tnut_narrow", tn_m3))
tn_m4 = tn_base.cut(Part.makeCylinder(2.1, 8.0, Vector(0, 0, -1.0), Vector(0, 0, 1)))
results.append(export_and_validate("tnut_m4_narrow", tn_m4))

# 6. end_cap (20x20 R5 cap + keyed diamond bore plug + 4x slot tabs)
cap_plate = make_rounded_rect_face(20.0, 20.0, 5.0, z=0.0).extrude(Vector(0.0, 0.0, 3.0))
cap_plug = make_diamond_prism(3.852, 8.2, z0=-8.0)
tab_px = Part.makeBox(2.2, 3.85, 6.2, Vector(6.3, -1.925, -6.0))
tab_nx = Part.makeBox(2.2, 3.85, 6.2, Vector(-8.5, -1.925, -6.0))
tab_py = Part.makeBox(3.85, 2.2, 6.2, Vector(-1.925, 6.3, -6.0))
tab_ny = Part.makeBox(3.85, 2.2, 6.2, Vector(-1.925, -8.5, -6.0))
end_cap = cap_plate.fuse([cap_plug, tab_px, tab_nx, tab_py, tab_ny])
results.append(export_and_validate("end_cap", end_cap))

# 7. mounting_foot (44x44x5 R6 flange + 4x M5 holes + 20x20 R5 collar + diamond boss)
foot_plate = make_rounded_rect_face(44.0, 44.0, 6.0, z=0.0).extrude(Vector(0.0, 0.0, 5.0))
foot_collar = make_rounded_rect_face(20.0, 20.0, 5.0, z=4.8).extrude(Vector(0.0, 0.0, 6.2))
foot_post = make_diamond_prism(3.852, 10.2, z0=10.8)
foot = foot_plate.fuse([foot_collar, foot_post])
m5_holes = [
    Part.makeCylinder(2.75, 10.0, Vector(x, y, -1.0), Vector(0, 0, 1))
    for (x, y) in [(15.0, 15.0), (-15.0, 15.0), (-15.0, -15.0), (15.0, -15.0)]
]
foot = foot.cut(m5_holes)
results.append(export_and_validate("mounting_foot", foot))

val_path = os.path.join(PARTS_DIR, "step_validation.json")
with open(val_path, "w", encoding="utf-8") as fp:
    json.dump(results, fp, indent=2)

result = foot
