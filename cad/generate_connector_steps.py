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
    return Part.Face(Part.Wire(edges))


def make_diamond_prism(across_flats, length, z0=0.0):
    v = across_flats / math.sqrt(2.0)
    pts = [
        Vector(0.0, v, z0),
        Vector(v, 0.0, z0),
        Vector(0.0, -v, z0),
        Vector(-v, 0.0, z0),
        Vector(0.0, v, z0),
    ]
    return Part.Face(Part.makePolygon(pts)).extrude(Vector(0.0, 0.0, length))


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

# 1. profile_beam (200 mm vertical print-ready extrusion from master Frame1-S1.step)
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

# 2. corner_l_90 (45-deg-seated lightweight gusset with pocket & diamond bolt holes, zero supports)
g_outer = Part.Face(Part.makePolygon([
    Vector(-21.0, 0.0, 0.0), Vector(21.0, 0.0, 0.0), Vector(0.0, 0.0, 21.0), Vector(-21.0, 0.0, 0.0)
])).extrude(Vector(0.0, 16.0, 0.0))
g_outer.translate(Vector(0.0, -8.0, 0.0))

g_pocket = Part.Face(Part.makePolygon([
    Vector(-8.5, 0.0, 4.0), Vector(8.5, 0.0, 4.0), Vector(0.0, 0.0, 12.5), Vector(-8.5, 0.0, 4.0)
])).extrude(Vector(0.0, 20.0, 0.0))
g_pocket.translate(Vector(0.0, -10.0, 0.0))

def make_y_diamond_hole(cx, cz, r=1.6):
    pts = [
        Vector(cx, -10.0, cz + r),
        Vector(cx + r, -10.0, cz),
        Vector(cx, -10.0, cz - r),
        Vector(cx - r, -10.0, cz),
        Vector(cx, -10.0, cz + r),
    ]
    return Part.Face(Part.makePolygon(pts)).extrude(Vector(0.0, 20.0, 0.0))

rib_r = Part.Face(Part.makePolygon([
    Vector(16.8, 0.0, 3.8), Vector(18.6, 0.0, 5.6), Vector(6.6, 0.0, 17.6), Vector(4.8, 0.0, 15.8), Vector(16.8, 0.0, 3.8)
])).extrude(Vector(0.0, 3.8, 0.0))
rib_r.translate(Vector(0.0, -1.9, 0.0))

rib_l = Part.Face(Part.makePolygon([
    Vector(-4.8, 0.0, 15.8), Vector(-6.6, 0.0, 17.6), Vector(-18.6, 0.0, 5.6), Vector(-16.8, 0.0, 3.8), Vector(-4.8, 0.0, 15.8)
])).extrude(Vector(0.0, 3.8, 0.0))
rib_l.translate(Vector(0.0, -1.9, 0.0))

l_solid = g_outer.fuse([rib_r, rib_l]).cut([g_pocket, make_y_diamond_hole(-13.8, 3.6), make_y_diamond_hole(13.8, 3.6)])
results.append(export_and_validate("corner_l_90", l_solid))

# 3. corner_cube_3way (Hollow 20x20x20 R5 hub with 3 orthogonal 45-deg diamond sockets, zero supports)
hub = make_rounded_rect_face(20.0, 20.0, 5.0, z=0.0).extrude(Vector(0.0, 0.0, 20.0))
sock_z = make_diamond_prism(4.08, 24.0, z0=-2.0)
sock_x = make_diamond_prism(4.08, 24.0, z0=-12.0)
sock_x.rotate(Vector(0, 0, 0), Vector(0, 1, 0), 90.0)
sock_x.translate(Vector(0.0, 0.0, 10.0))
sock_y = make_diamond_prism(4.08, 24.0, z0=-12.0)
sock_y.rotate(Vector(0, 0, 0), Vector(1, 0, 0), -90.0)
sock_y.translate(Vector(0.0, 0.0, 10.0))
cube_3way = hub.cut([sock_z, sock_x, sock_y])
results.append(export_and_validate("corner_cube_3way", cube_3way))

# 4. diamond_key_pin (Flat-printed 3.802 x 3.802 x 22 mm coupling pin with 0.55 mm end chamfers)
hs = 3.802 * 0.5
hl = 11.0
ch = 0.55
pin_pts = [
    Vector(-hl + ch, -hs, 0.0), Vector(hl - ch, -hs, 0.0),
    Vector(hl, -hs + ch, 0.0), Vector(hl, hs - ch, 0.0),
    Vector(hl - ch, hs, 0.0), Vector(-hl + ch, hs, 0.0),
    Vector(-hl, hs - ch, 0.0), Vector(-hl, -hs + ch, 0.0),
    Vector(-hl + ch, -hs, 0.0),
]
diamond_pin = Part.Face(Part.makePolygon(pin_pts)).extrude(Vector(0.0, 0.0, 3.802))
results.append(export_and_validate("diamond_key_pin", diamond_pin))

# 5. joiner_inline_t (flange-down Z=0, slimmed low-filament web)
flange_main = Part.makeBox(48.0, 5.80, 1.80, Vector(-24.0, -2.90, 0.0))
neck_main = Part.makeBox(48.0, 3.80, 2.40, Vector(-24.0, -1.90, 1.80))
flange_stem = Part.makeBox(5.80, 26.0, 1.80, Vector(-2.90, 0.0, 0.0))
neck_stem = Part.makeBox(3.80, 26.0, 2.40, Vector(-1.90, 0.0, 1.80))
h1 = Part.makeCylinder(1.6, 8.0, Vector(-14.0, 0.0, -1.0), Vector(0, 0, 1))
h2 = Part.makeCylinder(1.6, 8.0, Vector(14.0, 0.0, -1.0), Vector(0, 0, 1))
h3 = Part.makeCylinder(1.6, 8.0, Vector(0.0, 16.0, -1.0), Vector(0, 0, 1))
t_joiner = flange_main.fuse([neck_main, flange_stem, neck_stem]).cut([h1, h2, h3])
results.append(export_and_validate("joiner_inline_t", t_joiner))

inline_joiner = flange_main.fuse([neck_main]).cut([h1, h2])
results.append(export_and_validate("joiner_inline", inline_joiner))

# 6. tnut_narrow (M3 + M4, flange-down Z=0)
tn_flange = make_rounded_rect_face(10.0, 5.80, 0.5, z=0.0).extrude(Vector(0.0, 0.0, 1.80))
tn_neck = Part.makeBox(6.8, 3.80, 2.40, Vector(-3.4, -1.90, 1.80))
tn_base = tn_flange.fuse([tn_neck])
results.append(export_and_validate("tnut_narrow", tn_base.cut(Part.makeCylinder(1.6, 8.0, Vector(0, 0, -1.0), Vector(0, 0, 1)))))
results.append(export_and_validate("tnut_m4_narrow", tn_base.cut(Part.makeCylinder(2.1, 8.0, Vector(0, 0, -1.0), Vector(0, 0, 1)))))

# 7. end_cap (cap-down Z=0, hollow diamond plug + 4 vertical tabs)
cap_plate = make_rounded_rect_face(20.0, 20.0, 5.0, z=0.0).extrude(Vector(0.0, 0.0, 2.4))
cap_plug = make_diamond_prism(3.802, 8.2, z0=2.2)
tab_px = Part.makeBox(2.0, 3.80, 6.2, Vector(6.4, -1.90, 2.2))
tab_nx = Part.makeBox(2.0, 3.80, 6.2, Vector(-8.4, -1.90, 2.2))
tab_py = Part.makeBox(3.80, 2.0, 6.2, Vector(-1.90, 6.4, 2.2))
tab_ny = Part.makeBox(3.80, 2.0, 6.2, Vector(-1.90, -8.4, 2.2))
cap_hole = make_diamond_prism(2.10, 13.0, z0=-1.0)
end_cap = cap_plate.fuse([cap_plug, tab_px, tab_nx, tab_py, tab_ny]).cut(cap_hole)
results.append(export_and_validate("end_cap", end_cap))

# 8. mounting_foot (scalloped X-ear lightweight 4.0 mm baseplate + hollow collar + hollow diamond post)
def make_scalloped_base_face():
    s2 = math.sqrt(2.0) * 0.5
    r = 6.5
    q0_edges = []
    # Trace 1 quadrant CCW and rotate 4x
    def rot_v(v, q):
        if q == 0:
            return Vector(v.x, v.y, 0.0)
        if q == 1:
            return Vector(-v.y, v.x, 0.0)
        if q == 2:
            return Vector(-v.x, -v.y, 0.0)
        return Vector(v.y, -v.x, 0.0)

    all_edges = []
    for q in range(4):
        p0 = rot_v(Vector(11.5, 0.0, 0.0), q)
        p1 = rot_v(Vector(11.5, 4.5, 0.0), q)
        p2 = rot_v(Vector(15.0 + r * s2, 15.0 - r * s2, 0.0), q)
        pm = rot_v(Vector(15.0 + r * s2, 15.0 + r * s2, 0.0), q)
        p3 = rot_v(Vector(15.0 - r * s2, 15.0 + r * s2, 0.0), q)
        p4 = rot_v(Vector(4.5, 11.5, 0.0), q)
        p5 = rot_v(Vector(0.0, 11.5, 0.0), q)
        all_edges.extend([
            Part.makeLine(p0, p1),
            Part.makeLine(p1, p2),
            Part.Arc(p2, pm, p3).toShape(),
            Part.makeLine(p3, p4),
            Part.makeLine(p4, p5),
        ])
    return Part.Face(Part.Wire(all_edges))

foot_plate = make_scalloped_base_face().extrude(Vector(0.0, 0.0, 4.0))
foot_collar = make_rounded_rect_face(20.0, 20.0, 5.0, z=3.8).extrude(Vector(0.0, 0.0, 6.2))
foot_post = make_diamond_prism(3.802, 10.2, z0=9.8)
foot_center_hole = make_diamond_prism(2.10, 24.0, z0=-1.0)
m5_holes = [
    Part.makeCylinder(2.75, 8.0, Vector(x, y, -1.0), Vector(0, 0, 1))
    for (x, y) in [(15.0, 15.0), (-15.0, 15.0), (-15.0, -15.0), (15.0, -15.0)]
]
foot = foot_plate.fuse([foot_collar, foot_post]).cut(m5_holes + [foot_center_hole])
results.append(export_and_validate("mounting_foot", foot))

val_path = os.path.join(PARTS_DIR, "step_validation.json")
with open(val_path, "w", encoding="utf-8") as fp:
    json.dump(results, fp, indent=2)

result = foot
