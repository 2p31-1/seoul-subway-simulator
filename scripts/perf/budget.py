#!/usr/bin/env python3
"""perf-budget의 결과를 표로 만든다: budget.py 결과.jsonl [더...]

iPhone의 GPU 시간은 추정이다. M2 Pro(16코어)에서 잰 95%에 곱한다.
  찬 기기 1.15배: 공개된 Geekbench 6 Metal 점수로 A19 Pro는 M2(10코어)와 비슷하고(4.6만), A20 Pro는
                 그 1.4배(6.4만)다. M2 Pro의 코어는 M2의 1.6배다.
  더운 기기 1.75배: 오래 달려 GPU 성능이 3분의 2로 떨어진다고 가정한 값이다. 잰 것이 아니다.
50 fps(20 ms)는 넘으면 안 되는 최저선이다. 그래서 0단계의 99%가 더운 기기에서도 16.7 ms 안이어야
'남음'이다. '20 ms 넘음'은 CPU나 추정한 GPU가 20 ms를 넘은 프레임의 수다. CPU는 Mac에서 잰 그대로다."""
import json, sys
COLD, HOT = 1.15, 1.75
rows = [json.loads(l) for f in sys.argv[1:] for l in open(f) if l.startswith('{')]
def cell(v): return ' / '.join(f'{x:.1f}' for x in v)
def judge(ms): return '남음' if ms * HOT <= 16.7 else '더우면 빠듯함' if ms * HOT <= 20 else '더우면 넘음' if ms * COLD <= 16.7 else '넘음'
def over(r, k): return sum(cpu > 20 or gpu * k > 20 for cpu, gpu in r.get('each', []))
rides = [r for r in rows if 'frames' in r]
if rides:
    print('| 장면 | GPU ms | CPU ms | 그리기 | 삼각형(만) | GPU 메모리 MB | iPhone 추정 99%, 찬 / 더운 | 20 ms 넘음, 찬 / 더운 | 판정 |\n|---|---|---|---|---|---|---|---|---|')
    for r in sorted(rides, key=lambda r: -r['gpu'].get('전체', [0, 0, 0])[2]):
        g = r['gpu'].get('전체', [0, 0, 0, 0])
        print(f"| {r['id']} | {cell(g)} | {cell(r['cpu'])} | {r['draws'][1]:.0f} | {r['triangles'][1] / 1e4:.0f} | {r['gpu_mb']} | {g[2] * COLD:.1f} / {g[2] * HOT:.1f} | {over(r, COLD)} / {over(r, HOT)} | {judge(g[2])} |")
    names = sorted({n for r in rides for n in r['gpu']} - {'전체'})
    print('\n| 장면 | ' + ' | '.join(names) + ' |\n|---' + '|---' * len(names) + '|')
    for r in rides: print(f"| {r['id']} | " + ' | '.join(f"{r['gpu'][n][0]:.2f} / {r['gpu'][n][1]:.2f}" if n in r['gpu'] else '' for n in names) + ' |')
steps = [r for r in rows if 'step' in r]
for name in dict.fromkeys(r['id'] for r in steps):
    print(f'\n**{name}**, 단계마다 같은 화면\n\n| 단계 | 배율 | GPU 중앙값 | 0단계 대비 | 본 화면 | 그림자 | 그리기 | 삼각형(만) |\n|---|---|---|---|---|---|---|---|')
    mine = [r for r in steps if r['id'] == name]
    for r in mine:
        g = r['gpu']; first = mine[0]['gpu']['전체'][0]
        print(f"| {r['step']} | {r['scale']:.2f} | {g['전체'][0]:.2f} | {g['전체'][0] / first * 100:.0f}% | {g['main'][0]:.2f} | {g.get('그림자', [0])[0]:.2f} | {r['draws']} | {r['triangles'] / 1e4:.0f} |")
loads = [v for r in rows if 'load' in r for v in r['load']]
if loads: print(f'\n1분 부하 {min(loads):.0f}~{max(loads):.0f}')
