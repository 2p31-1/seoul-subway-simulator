"""해가 막 진 맑은 저녁의 하늘을 만든다.

    python3 scripts/sky/dusk.py native/assets/materials/dusk_clear_sky.hdr [미리보기.png]

사진을 쓰지 않고 색의 표와 잡음만으로 그린다. 색은 서울의 해 질 무렵 사진 여덟 장에서 하늘의 색을 재어
어림한 것이다. 표에는 화면에 보일 색을 적고, 앱의 톤 곡선(composite.frag)을 거꾸로 풀어 밝기로 바꾼다.
해의 방위는 낮 하늘의 해, 곧 lighting.rs의 SUNWARD와 같다. 미리보기에만 Pillow가 든다.
"""
import math, random, sys

W, H = 1024, 512
SUN = math.atan2(.4632, .6375)
# lighting.rs의 저녁: 배경의 세기 .72*1.48, 노출 .81, 대비 .5.
GAIN, CONTRAST = .72 * 1.48 * .81 * 1.03, .5
# 고도마다 해 쪽, 옆, 해의 반대쪽의 색.
SKY = [
    (0, (250, 206, 158), (229, 208, 196), (181, 180, 197)),
    (4, (251, 214, 174), (227, 211, 205), (197, 186, 201)),
    (10, (248, 224, 200), (216, 212, 215), (197, 193, 208)),
    (22, (225, 220, 218), (190, 201, 216), (172, 187, 208)),
    (45, (170, 187, 207), (150, 174, 201), (136, 163, 194)),
    (90, (116, 149, 187), (116, 149, 187), (116, 149, 187)),
]


def shown(h, k):
    x = max(h, 0) * GAIN * (1., 1.008, 1.025)[k]
    x += (.1875 * (max(x, 1e-5) / .15) ** 1.32 - x) * CONTRAST
    c = min(max((x * (2.51 * x + .03)) / (x * (2.43 * x + .59) + .14), 0), 1)
    return 255 * (12.92 * c if c < .0031308 else 1.055 * c ** (1 / 2.4) - .055)


def inverse(k):
    table, h = [], 0.
    for v in range(256):
        while shown(h, k) < v and h < 30:
            h += .0005 + h * .001
        table.append(h)
    return table


BACK = [inverse(k) for k in range(3)]


def light(c):
    out = []
    for k, v in enumerate(c):
        # 흰색에 가까운 끝에서는 화면의 색이 거의 같은데 밝기만 몇 배로 뛴다. 그대로 두면 번짐이 붉게 물든다.
        v = min(v, 249.99)
        i = int(v)
        out.append(BACK[k][i] + (BACK[k][i + 1] - BACK[k][i]) * (v - i))
    return out


def smooth(a, b, x):
    t = min(max((x - a) / (b - a), 0), 1)
    return t * t * (3 - 2 * t)


random.seed(19)
LATTICE = [random.random() for _ in range(65536)]


def noise(x, y):
    i, j = math.floor(x), math.floor(y)
    u, v = x - i, y - j
    u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v)
    at = lambda a, b: LATTICE[(a & 255) * 256 + (b & 255)]
    p, q = at(i, j), at(i, j + 1)
    p += (at(i + 1, j) - p) * u
    q += (at(i + 1, j + 1) - q) * u
    return p + (q - p) * v


def layers(x, y, n):
    total, weight = 0., .5
    for _ in range(n):
        total += weight * noise(x, y)
        x, y, weight = x * 2.03 + 17.1, y * 2.03 + 5.3, weight / 2
    return total / (1 - 2 * weight)


def clear(up, away):
    """맑은 하늘. `up`은 고도, `away`는 해의 방위에서 벗어난 각의 코사인."""
    k = next(i for i in range(len(SKY) - 1) if up <= SKY[i + 1][0])
    a, b = SKY[k], SKY[k + 1]
    t = (up - a[0]) / (b[0] - a[0])
    t = t * t * (3 - 2 * t) if k == 0 else t
    side = [[a[i][c] + (b[i][c] - a[i][c]) * t for c in range(3)] for i in (1, 2, 3)]
    # 옆에서 해 쪽으로 갈수록 빨리 밝아진다.
    s = abs(away) ** (1.6 if away > 0 else 1.)
    return [side[1][c] + (side[0 if away > 0 else 2][c] - side[1][c]) * s for c in range(3)]


def pixel(up, turn):
    away = math.cos(turn - SUN)
    out = light(clear(max(up, 0), away))
    rise = math.radians(up)
    near = math.cos(rise) * away
    # 지평선 바로 밑에 있는 해의 둘레.
    glow = .55 * math.exp(-(1 - near) / .012) + .22 * math.exp(-(1 - near) / .07)
    out = [o + glow * g for o, g in zip(out, (1., .60, .28))]
    if up < 0:
        # 땅 밑은 보이지 않고 반사와 물에만 쓰인다. 지평선의 빛이 내려갈수록 땅의 색으로 어두워진다.
        t = smooth(0, 16, -up)
        return [b * (1 - t) + g * t for b, g in zip(out, (.05, .049, .05))]
    # 높고 얇은 구름. 해 쪽은 밑에서 받은 살구색 빛, 반대쪽은 잿빛이 도는 자주색이다.
    far = 1 / (math.sin(rise) + .10)
    x, z = math.cos(turn) * math.cos(rise) * far, math.sin(turn) * math.cos(rise) * far
    bend = layers(x * .5 + 40, z * .5 + 11, 3)
    veil = layers(x * .42 + 1.3 * bend + 7, z * 1.5 + 2.1 * bend + 3, 5)
    patch = layers(x * .23 + 91, z * .23 + 60, 3)
    cover = smooth(.44, .72, veil) * smooth(.34, .60, patch) * smooth(1, 8, up) * .78
    if cover > 0:
        s = .5 + .5 * near
        lit = light([a + (b - a) * s ** 1.5 for a, b in zip((176, 170, 190), (255, 214, 184))])
        out = [o * (1 - cover) + l * 1.04 * cover for o, l in zip(out, lit)]
    return out


def packed(c):
    top = max(c)
    if top < 1e-9:
        return bytes(4)
    e = math.frexp(top)[1]
    return bytes([min(255, int(v * 2. ** (8 - e))) for v in c] + [e + 128])


def main():
    rows = [[pixel(90 - 180 * (y + .5) / H, ((x + .5) / W - .5) * 2 * math.pi) for x in range(W)] for y in range(H)]
    with open(sys.argv[1], 'wb') as f:
        f.write(b'#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y %d +X %d\n' % (H, W))
        for row in rows:
            data = [packed(c) for c in row]
            f.write(bytes([2, 2, W >> 8, W & 255]))
            for k in range(4):
                line = bytes(d[k] for d in data)
                at = 0
                while at < W:
                    run = at
                    while run < W and run - at < 127 and line[run] == line[at]:
                        run += 1
                    if run - at > 2:
                        f.write(bytes([128 + run - at, line[at]]))
                        at = run
                        continue
                    end = at
                    while end < W and end - at < 128 and not (end + 2 < W and line[end] == line[end + 1] == line[end + 2]):
                        end += 1
                    f.write(bytes([end - at]) + line[at:end])
                    at = end
    if len(sys.argv) > 2:
        from PIL import Image
        view = Image.new('RGB', (1600, 900))
        for n in range(4):
            tile = Image.new('RGB', (800, 450))
            put = tile.load()
            yaw = SUN + n * math.pi / 2
            for j in range(450):
                for i in range(800):
                    a, b = (i - 400) / 400 * 1.05, (300 - j) / 400 * 1.05
                    turn = yaw + math.atan(a)
                    up = math.atan2(b, math.hypot(1, a))
                    x = int((turn / (2 * math.pi) + .5) % 1 * W)
                    y = min(H - 1, max(0, int((.5 - up / math.pi) * H)))
                    put[i, j] = tuple(int(shown(v, k)) for k, v in enumerate(rows[y][x]))
            view.paste(tile, (n % 2 * 800, n // 2 * 450))
        view.save(sys.argv[2])


main()
