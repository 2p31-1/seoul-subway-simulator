"""Offline adult portrait and visible hand meshes from explicitly CC0 geometry.

Inputs are data files only. The body is never exported: keep the head through
the shirt collar, and a separate wrist/hand piece tucked inside a long sleeve.
"""
from collections import defaultdict
from hashlib import sha256
from math import cos, dist, exp, pi, sin, sqrt
from pathlib import Path
import argparse
import json
import struct
from convert import bounds, check, cross, dot, mix, ramp, smooth, sub, unit, weights

DATA = 'src/makehuman/data/'
REVISION = 'a8bc2d54ff0ac92e78ff71431b1023eda42bf482'
SOURCE = 'https://github.com/makehumancommunity/makehuman/tree/' + REVISION + '/makehuman/data'
# Two adult review subjects. Variation parameters below
# are authored artistic choices, not anthropometric classifications.
#                       age   width  length  cheek   jaw   bridge  lid    line   lips  brow
STYLES = {
    'a01': ('female',    .04,  -.15,    .15,    .21,  -.22,    .10, -.30,   .14,  -.06,   .05),
    'a07': ('male',      .38,  -.16,    .19,    .06,   .24,    .15, -.23,  -.11,   .14,  -.06),
}
HEADER = struct.Struct('<4sBHH')
VERT = struct.Struct('<3h3b3B3B2BB')
TRI = struct.Struct('<3H')
SKIN, FIXED = 1, 0


def plus(a, b):
    return tuple(x + y for x, y in zip(a, b))


def scale(p, s):
    return tuple(x * s for x in p)


def lerp(a, b, t):
    return tuple(mix(x, y, t) for x, y in zip(a, b))


def mean(vs):
    return tuple(sum(v) / len(v) for v in zip(*vs))


class Source:
    def __init__(self, root):
        self.root = root.resolve()
        self.allowed = {s.split('\t')[0] for s in (self.root/'ALLOWED.txt').read_text().splitlines()
                        if s.startswith(DATA) and '\tCC0 ' in s}
        self.hashes = {}
        self.base, self.groups = [], defaultdict(list)
        group = ''
        for row in self.load('3dobjs/base.obj').splitlines():
            if row.startswith('g '):
                group = row[2:].strip()
            elif row.startswith('v '):
                self.base.append(tuple(map(float, row.split()[1:])))
            elif row.startswith('f ') and (group == 'body' or group.startswith(('joint-', 'helper-l-eye', 'helper-r-eye'))):
                self.groups[group].append(tuple(int(f.split('/')[0]) - 1 for f in row.split()[1:]))
        check(len(self.base) < 24000 and len(self.groups['body']) > 10000, 'unfamiliar basemesh')

    def load(self, path):
        key = DATA + path
        name = self.root/key
        check(str(Path(key).parent) in self.allowed and name.resolve() == name, 'unlisted ' + key)
        check(name.suffix in ('.obj', '.target', '.mhw') and name.stat().st_size < 3_000_000, 'input type')
        raw = name.read_bytes()
        text = raw.decode('utf-8-sig')
        head = text[:1300].casefold()
        check('agpl' not in text.casefold() and 'cc-by' not in text.casefold(), 'conflicting licence ' + key)
        if name.suffix == '.mhw':
            check(json.loads(text)['license'] == 'CC0', 'unrecognised weights')
        else:
            check('explicitly released as cc0' in head, 'no CC0 statement ' + key)
        self.hashes[path] = sha256(raw).hexdigest()
        return text

    def morph(self, style):
        sex, age, width, length, cheek, jaw, nose, lid, corner, lips, brow = STYLES[style]
        points = self.base.copy()
        def blend(path, factor):
            for row in self.load('targets/' + path + '.target').splitlines():
                if not row.strip() or row.startswith('#'):
                    continue
                i, x, y, z = row.split()
                idx = int(i)
                check(0 <= idx < len(points), 'target index')
                p = points[idx]
                points[idx] = (p[0]+factor*float(x), p[1]+factor*float(y), p[2]+factor*float(z))
        for name, factor in [('young', 1. - age), ('old', age)]:
            blend(f'macrodetails/asian-{sex}-{name}', factor)
        def pair(path, amount, minus='decr', positive='incr'):
            blend(path + '-' + (minus if amount < 0 else positive), abs(amount))
        pair('head/head-scale-horiz', width)
        pair('head/head-scale-vert', length)
        pair('chin/chin-width', jaw)
        pair('nose/nose-scale-depth', nose)
        pair('mouth/mouth-scale-horiz', lips)
        pair('forehead/forehead-scale-vert', brow)
        for s in ('l', 'r'):
            pair(f'cheek/{s}-cheek-bones', cheek)
            pair(f'eyes/{s}-eye-eyefold', lid, 'down', 'up')
            pair(f'eyes/{s}-eye-corner2', corner, 'down', 'up')
        return points

    def indices(self, name):
        return sorted({i for face in self.groups[name] for i in face})

    def point(self, points, name):
        return mean([points[i] for i in self.indices('joint-' + name)])


def inspect(source, points):
    for name in ('head', 'head-2', 'neck', 'l-eye', 'r-eye', 'mouth', 'jaw', 'l-upperlid',
                 'l-lowerlid', 'l-hand', 'l-hand-2', 'l-hand-3', 'l-shoulder', 'l-elbow',
                 'l-finger-3-1', 'l-finger-3-4', 'l-finger-1-3', 'l-finger-5-3'):
        print(name, [round(x, 4) for x in source.point(points, name)])
    for name in ('helper-l-eye',):
        group = [points[i] for i in source.indices(name)]
        print(name, len(group), bounds(group))
    skin = [points[i] for i in source.indices('body')]
    print('skin', len(skin))
    bottom = source.point(points, 'l-eye')[1] - 2.0
    for i in range(17):
        y = bottom + .20*i
        group = [(x,z) for x,h,z in skin if abs(h-y)<.1]
        print(round(y, 2), len(group), [(round(a,2), round(b,2)) for a,b in bounds(group)])


class Piece:
    """CCP1. Shared topology across poses, three non-negative joint weights."""
    def __init__(self, kind):
        self.kind = kind
        self.vertices = []
        self.faces = []

    def add(self, p, tint, bones, zone=SKIN):
        i = len(self.vertices)
        self.vertices.append((p, tint, bones, zone))
        return i

    def grid(self, rows, cols, sample, wrap=False):
        start = len(self.vertices)
        for j in range(rows):
            for i in range(cols):
                self.add(*sample(j, i))
                if j and (i + 1 < cols or wrap):
                    a = start + (j - 1) * cols + i
                    b = a + 1 if i + 1 < cols else a + 1 - cols
                    self.faces.extend([(a, b, b + cols), (a, b + cols, a + cols)])

    def shell(self, source, selected):
        remap = {i:self.add(*v) for i,v in sorted(selected.items())}
        for f in source.groups['body']:
            if any(i not in remap for i in f):
                continue
            for i in range(1, len(f) - 1):
                self.faces.append((remap[f[0]], remap[f[i]], remap[f[i + 1]]))

    def pack(self):
        coords = [tuple(round(a * 10000) for a in p) for p, *_ in self.vertices]
        normals = [[0., 0., 0.] for _ in coords]
        faces = []
        for i, j, k in self.faces:
            n = cross(sub(coords[j], coords[i]), sub(coords[k], coords[i]))
            if dot(n, n) == 0:
                continue
            faces.append((i, j, k))
            for idx in (i, j, k):
                for t in range(3):
                    normals[idx][t] += n[t]
        used = sorted({i for f in faces for i in f})
        indices = {v:i for i,v in enumerate(used)}
        check(len(used)<13000 and len(faces)<25000, 'too many vertices')
        blob = bytearray(HEADER.pack(b'CCP1', self.kind, len(used), len(faces)))
        for i in used:
            p, tint, bones, zone = self.vertices[i]
            check(0.58 < p[1] < 1.76 and abs(p[0]) < 0.40 and abs(p[2]) < .21, 'body bounds')
            normal = unit(normals[i])
            blob.extend(VERT.pack(*coords[i], *(round(v * 127) for v in normal),
                                  *(min(255,max(0,round(v * 192))) for v in tint), *weights(bones), zone))
        for f in faces:
            blob.extend(TRI.pack(*(indices[i] for i in f)))
        return bytes(blob)


def gaussian(x, y):
    return exp(-x*x-y*y)


def irises(piece, centre, radius, age):
    # Fill the existing eye sockets. Build concentric rings from back to
    # front, with an actual iris and pupil, no face or iris photographs.
    x, y, z = centre
    rings = [(-.97, (.38,.35,.3)), (-.52, (.56,.51,.47)), (0., (.63,.59,.53)),
             (.52,(.71,.67,.59)), (.76,(.74,.7,.61)), (.872,(.73,.68,.62)),
             (.891,(.021,.014,.012)), (.927,(.067,.039,.022)),
             (.977,(.102,.054,.024)), (.984,(.012,.009,.011)),
             (.997,(.008,.009,.011)), (1.,(.008,.008,.009))]
    def eye(r, n):
        depth, tint = rings[r]
        a = n * 2*pi/24
        k = radius * sqrt(1.-depth*depth)
        shade = (.79 if r<=5 else .97) - .22*max(0.,sin(a))
        # Upper lid casts a soft shadow over both sclera and iris.
        shade *= 1.-.31*smooth(.0002,.005,k*sin(a))
        if r==8 and n in (8,9):
            tint = (.93,.89,.81)
        return (x+k*cos(a), y+k*sin(a), z+depth*radius), scale(tint,shade), {4:1.}, FIXED
    piece.grid(len(rings),24,eye,True)


def lashes(piece,eye,style):
    # Upper lid rims in local millimetres, traced from the aperture of each
    # generated mesh. Taper out both ends instead of an opaque eye outline.
    lashes = {
        'a01': [(18.5,1577,100),(20,1579.4,101),(22,1580.9,101.5),
                (25,1582.3,102.8),(29,1582.7,103.3),(33,1582.6,103.3),
                (36,1581.7,102),(39,1580,99.6),(41.5,1578.7,97.4)],
        'a07': [(20,1575.6,102.5),(22,1577.4,103.3),(24,1579.1,103.9),
                (27,1580.6,104.8),(30,1581.1,105.5),(34,1581.1,105.0),
                (38,1580.5,104.5),(40.5,1579.4,102.8),(43,1578.9,100.)]
    }[style]
    sign = 1 if eye[0]>0 else -1
    def lid(r,n):
        a = n if sign==1 else len(lashes)-1-n
        x,y,z = lashes[a]
        t = a/(len(lashes)-1)
        width = (.08+sin(t*pi))*(1.13 if style=='a01' else .8)
        p = (sign*x*.001,(y+.07*sin(pi*t)+r*width)*.001,(z+.62+r*.28)*.001)
        color = (.043,.028,.022) if r==0 else (.109,.071,.054)
        return p,color,{4:1.},FIXED
    piece.grid(2,len(lashes),lid)
    # Short individual hairs along the outer edge of the upper eyelid.
    for a in range(8):
        i=4+a//2
        f=.39*(a%2)+.17
        x,y,z = lerp(lashes[i],lashes[i+1],f)
        y += .07*sin(pi*(i+f)/8.)
        length = (1.18+.43*sin(a*17))*(1.14 if style=='a01' else .75)
        def lash(j,n):
            xoff=(n-.5)*(.36 if j==0 else .08)
            p=((sign*(x+length*j)+xoff)*.001,(y+.4+length*j)*.001,(z+.66+j*length)*.001)
            return p,(.043,.029,.021),{4:1.},FIXED
        piece.grid(2,2,lash)


def eyebrows(piece, face, eye, age, style):
    # Place a ribbon against the brow ridge, following this face's own depth.
    x, y, z = eye
    s = 1 if x > 0 else -1
    sex, _, _, _, _, _, _, _, corner, _, arch = STYLES[style]
    male = sex=='male'
    thick = .0064 if male else .0038
    shade = .041 + .054 * age
    def ribbon(r,n):
        t = (n / 23. if s > 0 else 1 - n / 23.)
        u = x + s * (.047 * t - .021)
        w = y + (.019 if male else .016)
        w += (.0028 if male else .0059)*sin(pi*t**1.19) + .010*arch
        w += ((-.0026 if male else .0015) + corner*.003)*t
        taper = (.09+.91*smooth(0.,.14,t))*(1.-.97*t**2.25)
        w += (r/4.-.5)*thick*taper + .00023*sin(t*11.)
        opacity = (1.-.47*abs(r/2.-1.)**2)*smooth(0.,.22,t)*smooth(1.09,.78,t)
        tone = lerp((.37,.201,.155),scale((1.,.74,.63),shade),.50+.50*opacity)
        return (u,w,face(u,w)+.00048+.00026*(1.-abs(r/2.-1.))),tone,{4:1.},FIXED
    piece.grid(5,24,ribbon)


def front_depth(vertices, faces):
    # Interpolate actual triangle depths to avoid floating brow and lid strips.
    table = defaultdict(list)
    for tri in faces:
        pts = [vertices[i][0] for i in tri]
        if max(p[2] for p in pts) < 0.045:
            continue
        (a,b),(c,d),_=bounds(pts)
        for j in range(int(c*1000)-1,int(d*1000)+2):
            table[j].append((a,b,pts))
    def read(x,y):
        front = -1.
        for lo, hi, (a,b,c) in table.get(int(y*1000),[]):
            if lo<=x<=hi:
                u,v = sub(b,a),sub(c,a)
                det = u[0]*v[1]-u[1]*v[0]
                if abs(det)<1e-10:
                    continue
                s = ((x-a[0])*v[1]-(y-a[1])*v[0])/det
                t = ((y-a[1])*u[0]-(x-a[0])*u[1])/det
                if s >= -1e-6 and t >= -1e-6 and s+t <= 1.000001:
                    front = max(front, a[2]+s*u[2]+t*v[2])
        check(front>0.01,'brow not on face')
        return front
    return read


def head(source, points, style):
    sex, age, width, length, _, _, _, lid, _, lips, _ = STYLES[style]
    eye0 = [source.point(points, s+'-eye') for s in ('l','r')]
    centre = mean(eye0)
    body = source.indices('body')
    crown = max(points[i][1] for i in body)
    # Match the existing rig's eye line and hair envelope, preserving the
    # proportions of each distinct generated face. Y=1.50 is the head pivot.
    tall = (.116 + .020 * length) / (crown - centre[1])
    wide = min(.109, max(.090, .064 / abs(eye0[0][0] - eye0[1][0])))
    depth = (wide+tall)/2.
    def fit(p):
        x, y, z = sub(p,centre)
        return x * wide, 1.579 + tall*y, .085 + depth*z
    eyes = [fit(p) for p in eye0]
    # A jaw rotation helper is deep inside the head. Measure the visible
    # lip seam from the midline of these two final morphed profiles.
    seam_y = 1.5041 if style == 'a01' else 1.4968
    mouth = (0.,seam_y,.1078)
    eyes = [(x,y-(.00035 if style=='a01' else .00135),z+.0018) for x,y,z in eyes]
    nose = max(fit(points[i])[2] for i in body if abs(points[i][0]) < .2 and
               centre[1]-.59 < points[i][1] < centre[1])
    head = Piece(1)
    kept = {}
    for i in body:
        x, y, z = fit(points[i])
        if y<1.371 or abs(x)>.112 or abs(z)>.174:
            continue
        # The shirt line is inside the collar in the seated and standing rigs.
        if y < 1.480:
            neck = smooth(1.464,1.39,y)
            k = 1. + (min(1., .073 / max(.0001, sqrt(x*x + (z+.012)**2))) - 1.) * neck
            x, z = x*k, (z+.012)*k-.012
        y_offset = y-1.579
        near_front = smooth(.036,.073,z)
        d = abs(x)
        side = eyes[0] if x>0. else eyes[1]
        dx = d-abs(side[0])
        # Soften the lid contour around the eye opening. The underside is
        # shallow at the corners and gently bowed below the pupil.
        pupil_y = (1.5783 if style=='a01' else 1.5772)
        aperture = gaussian(dx/.0083,0.) * near_front
        y += (.00008*gaussian(0.,(y-pupil_y-.004)/.0031)
              -.00174*gaussian(0.,(y-pupil_y+.0044)/.0036))*aperture
        # Narrow the ears towards the helix and blend the lobes into the jaw.
        ear = smooth(.060,.078,d)*smooth(.07,.030,z)*smooth(-.05,-.022,z)
        ear *= smooth(1.49,1.526,y)*smooth(1.619,1.59,y)
        x *= 1.-ear*(.09 if sex=='female' else .055)
        y += ear*.004*smooth(1.56,1.52,y)
        # Make room for the short-cut cap behind and above the pinna. Avoid
        # changing the facial profile or creating a painted-on hair band.
        if sex=='male':
            under = smooth(1.575,1.617,y)*smooth(.086,.030,z)
            x *= 1.-.074*under
            z *= 1.-.074*under*smooth(.020,-.037,z)
        socket = gaussian(dx/.022, y_offset/.013) * near_front
        crease = gaussian(dx/.014,(y_offset-.006-.005*lid)/.0016) * near_front
        blush = gaussian((d-.046)/.027, (y_offset+.032)/.021)*near_front
        nostril = gaussian((d-.009)/.005, (y-seam_y-.021)/.0037) * smooth(.085,.107,z)
        bottom = smooth(1.39,1.52,y)
        lip_y = y - mouth[1]
        lip = gaussian(d/(.021+.008*lips),lip_y/.0086)*near_front
        seam = gaussian(d/.021,lip_y/.00125)*near_front
        light = (.75 + .25 * bottom) * (1. - .21*socket - .093*crease - .44*nostril - .53*seam)
        nasolabial = gaussian((d-.019+.23*(y-seam_y-.01))/.0045,(y-seam_y-.012)/.018)
        light *= 1.-(age*.29+.036)*nasolabial*near_front
        light *= 1.-.14*gaussian(dx/.011,(y-pupil_y+.006)/.0013)*near_front
        warmth = .076 * blush + .05 * gaussian(d/.014, y_offset/.052) * near_front
        tint = scale((1. + .13*warmth - .19*lip, 1. - warmth - .56*lip, 1. - .71*warmth - .39*lip), light)
        y += .009*smooth(1.566,1.48,y)*smooth(1.39,1.45,y)*near_front
        chest = smooth(1.427,1.374,y)
        skull = smooth(1.446,1.51,y)
        kept[i] = ((x, y, z), tint, {2:chest,3:1.-chest-skull,4:skull},SKIN)
    head.shell(source,kept)
    depth_at = front_depth(head.vertices, head.faces)
    # A recessed mouth interior closes the sub-millimetre lip gap in profile.
    def oral(r,n):
        u=n/12.-1.
        y=seam_y+.009*smooth(1.566,1.48,seam_y)+.005*(r-.5)
        return (.025*u,y,.1052-.013*u*u),(.051,.019,.016),{4:1.},FIXED
    head.grid(2,25,oral)
    for eye in eyes:
        irises(head, eye, .0137, age)
        lashes(head,eye,style)
        eyebrows(head, depth_at, eye, age, style)
    return head, dict(eyes=eyes,mouth=oral(0,12)[0],nose=nose,scale=[wide,tall,depth])


def basis(a,b,thumb):
    along = unit(sub(b,a))
    across = unit(cross(along, sub(thumb,a)))
    forward = unit(cross(across,along))
    return along, across, forward


def hands(source, points, long=True):
    # Each long-sleeved mesh ends inside its cuffs. A separate elbow-length
    # variant is for rolled sleeves. No shoulder or torso is retained.
    out = Piece(2 if long else 3)
    kept, anchors = {}, []
    table = json.loads(source.load('rigs/default_weights.mhw'))['weights']
    for side, (name, suffix) in enumerate([('l','L'),('r','R')]):
        sign = 1 - 2*side
        def joint(key):
            return source.point(points,name+'-'+key)
        elbow,wrist,knuckle,thumb = [joint(q) for q in ['elbow','hand','finger-3-1','finger-1-3']]
        end = joint('finger-3-4')
        anchors.append([elbow,wrist,knuckle,thumb,end])
        # Grip orientation is fixed by the thumb direction in both frames.
        axes = basis(wrist,knuckle,thumb)
        target = [(sign*.2178,1.083,-.010),(sign*.2687,.8434,0.),(sign*.2864,.7603,.002)]
        target_axes = basis(target[1],target[2],plus(target[1],(0.,0.,.055)))
        fore_axes = basis(elbow,wrist,thumb)
        new_fore = basis(target[0],target[1],plus(target[1],(0.,0.,.055)))
        candidates = set()
        for key, values in table.items():
            if key.endswith('.'+suffix) and key.startswith(('finger','metacarpal','wrist','lowerarm')):
                candidates.update(i for i,w in values if w>.01)
        stride = dist(target[0],target[1])/dist(elbow,wrist)
        ratio = dist(target[1],target[2])/dist(wrist,knuckle)
        for i in candidates:
            q = sub(points[i],wrist)
            down = dot(q,axes[0]) * ratio
            fore = dot(q,fore_axes[0]) * stride
            if fore < (-.046 if long else -.222):
                continue
            def carry(original,dest,k):
                p = target[1]
                for axis,new in zip(original,dest):
                    p = plus(p, scale(new,dot(q,axis)*k))
                return p
            f = carry(fore_axes,new_fore,stride)
            h = carry(axes,target_axes,ratio)
            p = lerp(f,h,smooth(-.025,.011,fore))
            upper = 5+side*5
            arm = smooth(.012,-.024,fore)
            fingers = smooth(.072,.098,down)
            if arm > 0:
                fingers = 0.
            color = .98 - .19*smooth(-.022,-.044,fore) if long else .98
            kept[i] = (p, (color,)*3,
                       {upper+2:arm,upper+3:1.-arm-fingers,upper+4:fingers},SKIN)
    out.shell(source,kept)
    return out, dict(anchors=anchors)


def haircut(style):
    """A side-part bob and a shorter combed cut. Keep a closed crown below
    irregular tapered locks so the scalp cannot show through at their roots.
    Each lock flows from a parting at the left temple towards the nape.
    """
    bob = style == 'a01'
    hair = Piece(4)
    rx,rz = (.091,.112) if bob else (.090,.126)
    cy,cz = 1.583,.011 if bob else .003
    ry = .133 if bob else .131
    part = -.27 if bob else -.49

    def point(a,t,lift=0.,tone=1.):
        # Each column travels down from the crown towards its own cut length.
        # A small twist opens the parting and sweeps the front locks sideways.
        u = min(1.,max(0.,t))
        front = cos(a)
        short = smooth(.42,.91,front)
        wave = .68*sin(5*a+1.6) + .32*sin(9*a+.35)
        side = sin(a-part)*(.5+.5*cos(a-part))/sqrt(.12**2+sin(a-part)**2)
        division = exp(-((sin(a-part)/.205)**2))*(.5+.5*front)
        if bob:
            theta = mix(1.53,1.155-.115*division+.026*wave+.040*sin(3*a),short)
            tail = .117*(1.-short)*smooth(.55,1.,u)*(1.+.037*wave)
            tip = -.008*(1.-short)*smooth(.83,1.,u)
        else:
            theta = mix(2.038,1.196+.031*wave-.069*division+.057*sin(2*a),smooth(-.74,.92,front))
            theta -= .145*exp(-((front-.11)/.34)**2)
            tail=0.
            tip=0.
        turn = a + (.25 if bob else .31)*side*(1.-u)**1.35 + (.27 if bob else .39)*sin(pi*u)
        q = .013+theta*u
        ridge = .00075*sin(27*a+1.1*u)+.00059*sin(39*a+u)
        volume = .003*sin(pi*u) + .002*sin(a*3+u*2)*u
        flow = lift + volume + (ridge-.0038*division)*sin(q)
        x = (rx+flow+tip)*sin(q)*sin(turn)
        z = (rz+flow+tip)*sin(q)*cos(turn)
        if bob:
            # Bring the face-framing locks in front of the ears.
            x *= 1.-.115*smooth(.75,.40,front)*smooth(.30,.78,u)
            z += .014*smooth(-.06,.51,front)*smooth(.80,.45,front)*smooth(.35,.76,u)
        else:
            # Tuck behind the ears, keep the sides close at the temple.
            x *= 1.-.048*exp(-((front-.20)/.31)**2)*smooth(.69,.95,u)
            z *= 1.-.070*smooth(.74,.99,u)*smooth(-.12,-.9,front)
        y = (ry+flow)*cos(q)-tail
        x += (.010 if bob else .014)*(1.-u)**2
        tint = tone*(1.+.091*sin(43*a)+.122*cos(26*a+u*3)-.24*division)
        return (x,cy+y,cz+z),(tint,)*3,{4:1.},2

    # Winding is reversed along the ring to point normals away from the scalp.
    hair.grid(18,80,lambda j,i:point(-i*2*pi/80,j/17.,tone=.82),True)
    # Fan close the crown, including the opposite side of the part.
    tip = hair.add((.010 if bob else .014,cy+ry,cz),(.82,)*3,{4:1.},2)
    for i in range(80):
        hair.faces.append((tip,(i+1)%80,i))
    for n in range(46 if bob else 42):
        count=46 if bob else 42
        a = n*2*pi/count + .015*sin(11*n)
        width = (.059 if bob else .064)*(1.+.28*sin(19*n))
        start = .045+.26*(.5+.5*cos(11*n))
        def lock(j,i):
            u=j/10.
            v=i/3.*2.-1.
            span = width*(1.-.91*u**5)
            t = mix(start,.992-.008*cos(7*n),u)
            angle = a - span*v+.022*sin(3*u+11*n)
            rise = .00072+.0025*(1.-abs(v)**2)*sin(pi*u)**.65 + .0004*cos(7*n)
            k = (.92+.31*(1.-abs(v))+.12*cos(41*n))*(.86+.16*sin(pi*u))
            return point(angle,t,rise,k)
        hair.grid(11,4,lock)
    # Thin, curved bundles that leave the main fringe at different lengths.
    for i in range(36):
        a = -.94+1.88*(i+.25*sin(i*13))/35.
        step = .11*sin(i*4.31)
        base = .61+.14*cos(i*11)
        length = .0018+.006*(.5+.5*sin(i*17))**3
        width=.002+.003*(.5+.5*cos(i*31))
        def edge(j,k):
            t = j/5.
            angle = a+step*(1.-t)+(1.-k)*width*(1.-.90*t)
            p,c,b,z = point(angle, mix(base,1.,t), .0021+.001*sin(t*pi),.92+.2*cos(31*i))
            px,py,pz=p
            py -= length*t**5
            px += .0015*sin(i*5)*t**3
            return (px,py,pz),c,b,z
        hair.grid(6,3,edge)
    if bob:
        # Separate light wisps with unequal lengths along the lower contour.
        for i in range(42):
            a=1.01+(2*pi-2.02)*(i+.32*sin(11*i))/42.
            def wisp(j,k):
                t=j/5.
                angle=a+.028*sin(i*3.7)*t+(1-k)*.004*(1.-.83*t)
                p,c,b,z=point(angle,.79+.21*t,.0016+.0009*cos(i*17),1.05+.18*sin(11*i))
                x,y,depth=p
                y-=(.002+.006*(.5+.5*cos(i*13.3)))*t**4
                return (x,y,depth),c,b,z
            hair.grid(6,3,wisp)
    return hair, {}


def generate(source, sample, part):
    if part == 'hair':
        piece, anchors = haircut(sample)
    else:
        points = source.morph(sample)
        piece, anchors = head(source,points,sample) if part == 'head' else hands(source,points,part == 'hands')
    data = piece.pack()
    _, kind, count, faces = HEADER.unpack_from(data)
    check(count>500 and faces>900,'missing geometry')
    report = dict(style=sample,part=part,kind=kind,sha256=sha256(data).hexdigest(),
                  vertices=count,triangles=faces,bytes=len(data))
    return data, report, anchors


def export(source, out, progress=lambda: None):
    out.mkdir(parents=True,exist_ok=True)
    results = {}
    parts = [('head', sample) for sample in STYLES]
    for part in ('hands','forearms','hair'):
        parts.extend((part,sample) for sample in ('a01','a07'))
    for part,sample in parts:
        progress()
        name = f'{part}-{sample}.bin'
        data,report,_ = generate(source,sample,part)
        (out/name).write_bytes(data)
        results[name] = report
        print(name, report['triangles'], report['bytes'], flush=True)
    info = dict(source=SOURCE, license='CC0-1.0', input_sha256=source.hashes, files=results)
    (out/'sources.json').write_text(json.dumps(info,indent=2,sort_keys=True)+'\n')


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('root',type=Path)
    cli.add_argument('sample',choices=list(STYLES)+['all'])
    cli.add_argument('--part',choices=('head','hands','forearms','hair'),default='head')
    mode = cli.add_mutually_exclusive_group(required=True)
    mode.add_argument('--inspect',action='store_true')
    mode.add_argument('--out',type=Path)
    arg = cli.parse_args()
    source = Source(arg.root)
    if arg.sample == 'all':
        check(arg.out is not None and arg.part=='head','all requires --out and no --part')
        export(source,arg.out)
        return
    if arg.inspect:
        inspect(source, source.morph(arg.sample))
        return
    data,report,anchors = generate(source,arg.sample,arg.part)
    out = arg.out
    out.mkdir(parents=True,exist_ok=True)
    key = arg.part+'-'+arg.sample
    output = out/(key+'.bin')
    output.write_bytes(data)
    report.update(source=SOURCE,license='CC0-1.0',input_sha256=source.hashes)
    (out/(key+'.json')).write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
    print(key,report['vertices'],report['triangles'],len(data),report['sha256'][:12])
    print('anchor',anchors)


if __name__ == '__main__':
    main()
