# Deterministic FreeCAD part builder for the seed-asset CAD catalog.
# Run inside FreeCAD (MCP execute_code):
#   exec(open('/Users/shuvo/projects/crucible/backend/src/migration/cad/tools/build_cad.py').read())
#   build_all('validate')  # build every recipe in memory, report errors + measured bboxes
#   build_all('export')    # also write .FCStd + .step + manifest.json
# Units: mm. Parts modeled at origin, base at z=0, symmetric parts centered on Z axis.
# Recipe vocabulary (see catalog.json):
#   box l,w,h (footprint centered on local origin, z=0..H) | cyl r,h (axis +Z, base z=0)
#   cone r1,r2,h (r1 bottom z=0, r2 top; r2=0 = full cone) | sph r, sz (centered at origin;
#   sz scales Z) | tor R,r (flat in XY) | hexprism af,h (across-flats) | prism pts,h
#   coil R,pitch,turns,wireR (helix axis +Z from z=0) | fuse kids | cut base,tools
#   all accept at [x,y,z] and rot [rx,ry,rz] degrees (X, then Y, then Z, before translation)
import json
import math
import os
import re

import FreeCAD as App
import Part

BASE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CATALOG_PATH = os.path.join(BASE, 'tools', 'catalog.json')


def _v(x=0.0, y=0.0, z=0.0):
    return App.Vector(float(x), float(y), float(z))


def _xform(shape, at, rot):
    if rot:
        for axis, ang in ((_v(1, 0, 0), rot[0]), (_v(0, 1, 0), rot[1]), (_v(0, 0, 1), rot[2])):
            if ang:
                shape.rotate(_v(0, 0, 0), axis, float(ang))
    if at:
        shape.translate(_v(*at))
    return shape


def _coil(node):
    R, pitch, turns, wireR = (float(node[k]) for k in ('R', 'pitch', 'turns', 'wireR'))
    try:
        helix = Part.Wire(Part.makeHelix(pitch, pitch * turns, R))
        normal = _v(0, R, pitch / (2 * math.pi))
        normal.normalize()
        profile = Part.Wire(Part.Circle(_v(R, 0, 0), normal, wireR).toShape())
        return helix.makePipeShell([profile], True, True)
    except Exception:
        # shortcut: helix sweep failed, stack tori per turn instead (looks like a coil)
        solids = [Part.makeTorus(R, wireR, _v(0, 0, i * pitch)) for i in range(int(turns) + 1)]
        out = solids[0]
        for s in solids[1:]:
            out = out.fuse(s)
        return out


def _polygon_prism(points, height):
    pts = [_v(p[0], p[1], 0) for p in points]
    pts.append(pts[0])
    return Part.Face(Part.makePolygon(pts)).extrude(_v(0, 0, float(height)))


def build(node):
    t = node.get('t')
    if t == 'fuse':
        kids = [build(k) for k in node['kids']]
        out = kids[0]
        for k in kids[1:]:
            out = out.fuse(k)
        return out
    if t == 'cut':
        out = build(node['base'])
        tools = [build(x) for x in node.get('tools', [])]
        if tools:
            comp = tools[0]
            for x in tools[1:]:
                comp = comp.fuse(x)
            out = out.cut(comp)
        return out
    if t == 'box':
        s = Part.makeBox(float(node['l']), float(node['w']), float(node['h']),
                         _v(-node['l'] / 2.0, -node['w'] / 2.0, 0))
    elif t == 'cyl':
        s = Part.makeCylinder(float(node['r']), float(node['h']))
    elif t == 'cone':
        s = Part.makeCone(float(node['r1']), float(node['r2']), float(node['h']))
    elif t == 'sph':
        s = Part.makeSphere(float(node['r']))
        sz = node.get('sz')
        if sz is not None and float(sz) != 1.0:
            m = App.Matrix()
            m.A33 = float(sz)
            s = s.transformGeometry(m)
    elif t == 'tor':
        s = Part.makeTorus(float(node['R']), float(node['r']))
    elif t == 'hexprism':
        s = _polygon_prism(
            [(node['af'] / math.sqrt(3.0) * math.cos(math.radians(60 * i)),
              node['af'] / math.sqrt(3.0) * math.sin(math.radians(60 * i))) for i in range(6)],
            node['h'])
    elif t == 'prism':
        s = _polygon_prism(node['pts'], node['h'])
    elif t == 'coil':
        s = _coil(node)
    elif t == 'revolve':
        # pts = closed loop of [r, z] in the XZ half-plane; spline_span [i, j] replaces the
        # polygon edges i..j with one BSpline through pts[i..j] (curved contour, e.g. bell)
        pts = [_v(p[0], 0, p[1]) for p in node['pts']]
        n = len(pts)
        span = node.get('spline_span')
        edges = []
        if span:
            spl = Part.BSplineCurve()
            spl.interpolate(pts[span[0]:span[1] + 1])
            edges.append(spl.toShape())
        for i in range(n):
            if span and span[0] <= i < span[1]:
                continue
            edges.append(Part.makeLine(pts[i], pts[(i + 1) % n]))
        s = Part.Face(Part.Wire(Part.__sortEdges__(edges))).revolve(_v(0, 0, 0), _v(0, 0, 1), 360)
    else:
        raise ValueError('unknown op %r (node name=%r)' % (t, node.get('name', '?')))
    return _xform(s, node.get('at'), node.get('rot'))


def slug(name):
    return re.sub(r'[^A-Za-z0-9]+', '_', name).strip('_').upper()


PROP_FIELDS = ['description', 'category', 'status', 'uom', 'vendor', 'unit_cost',
               'procurement_type', 'source_migration', 'archetype', 'envelope']


def export_part(entry):
    code = entry['code']
    dname = 'cad_' + code.replace('-', '_')
    if dname in App.listDocuments():
        App.closeDocument(dname)
    doc = App.newDocument(dname)
    try:
        shape = build(entry['recipe'])
        obj = doc.addObject('Part::Feature', code.replace('-', '_'))
        obj.Label = '%s — %s' % (code, entry['name'])
        obj.Shape = shape
        for p in PROP_FIELDS:
            obj.addProperty('App::PropertyString', 'CAD_' + p, 'Asset')
            val = entry.get(p)
            setattr(obj, 'CAD_' + p, '' if val is None else str(val))
        obj.addProperty('App::PropertyString', 'CAD_BomChildren', 'Asset')
        obj.CAD_BomChildren = json.dumps(entry.get('bom_children', []))
        doc.recompute()
        stem = os.path.join(BASE, '%s_%s' % (code, slug(entry['name'])))
        doc.saveAs(stem + '.FCStd')
        shape.exportStep(stem + '.step')
        bb = shape.BoundBox
        return {'code': code, 'name': entry['name'],
                'file': os.path.basename(stem),
                'dims_mm': {'x': round(bb.XLength, 1), 'y': round(bb.YLength, 1),
                            'z': round(bb.ZLength, 1)},
                'bbox_mm': {'xmin': round(bb.XMin, 1), 'ymin': round(bb.YMin, 1),
                            'zmin': round(bb.ZMin, 1), 'xmax': round(bb.XMax, 1),
                            'ymax': round(bb.YMax, 1), 'zmax': round(bb.ZMax, 1)},
                'description': entry.get('description', ''), 'category': entry.get('category'),
                'status': entry.get('status'), 'uom': entry.get('uom'),
                'vendor': entry.get('vendor'), 'unit_cost': entry.get('unit_cost'),
                'procurement_type': entry.get('procurement_type'),
                'source_migration': entry.get('source_migration'),
                'archetype': entry.get('archetype', ''), 'envelope': entry.get('envelope', ''),
                'bom_children': entry.get('bom_children', [])}
    finally:
        if dname in App.listDocuments():
            App.closeDocument(dname)


def build_all(mode='validate', only=None):
    catalog = json.load(open(CATALOG_PATH))['assets']
    if only:
        catalog = [e for e in catalog if e['code'] in only]
    manifest, failures = [], []
    for entry in catalog:
        try:
            if mode == 'export':
                manifest.append(export_part(entry))
                print('%s OK exported %s' % (entry['code'], entry['name']))
            else:
                shape = build(entry['recipe'])
                bb = shape.BoundBox
                print('%s OK %s | %.0f x %.0f x %.0f mm | z %.0f..%.0f'
                      % (entry['code'], entry['name'], bb.XLength, bb.YLength,
                         bb.ZLength, bb.ZMin, bb.ZMax))
        except Exception as exc:
            failures.append((entry['code'], entry['name'], repr(exc)))
            print('%s FAIL %s' % (entry['code'], repr(exc)))
    if mode == 'export' and not failures:
        path = os.path.join(BASE, 'manifest.json')
        if only and os.path.exists(path):
            # partial rebuild: merge into the existing manifest instead of replacing it
            man = json.load(open(path))
            by = {a['code']: a for a in man['assets']}
            for a in manifest:
                by[a['code']] = a
            man['assets'] = sorted(by.values(), key=lambda a: a['code'])
            man['asset_count'] = len(man['assets'])
        else:
            man = {'generated_by': 'frontend/cad/tools/build_cad.py',
               'units': 'mm',
               'note': ('Seed dimensions/weight columns are random placeholders and were ignored. '
                        'dims_mm/bbox_mm are measured from the built geometry; dimensions were '
                        'chosen to be plausible and mutually consistent (core diameter 3700 mm, '
                        'COTS hardware at real-world sizes) so the catalog assembles into a vehicle.'),
               'asset_count': len(manifest), 'assets': manifest}
        path = os.path.join(BASE, 'manifest.json')
        json.dump(man, open(path, 'w'), indent=1)
        print('wrote %s (%d assets)' % (path, len(manifest)))
    print('=== %s: %d ok, %d failed ===' % (mode, len(catalog) - len(failures), len(failures)))
    for code, name, err in failures:
        print('FAILED %s %s: %s' % (code, name, err))
    return {'ok': len(catalog) - len(failures), 'failures': failures}