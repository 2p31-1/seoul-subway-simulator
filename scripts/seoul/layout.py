"""Read-only import of RailNetwork-Tools station codes and schematic cross sections."""
from pathlib import Path
from openpyxl import load_workbook
import sys,json
from collections import Counter

root=Path(sys.argv[1])
def sheet(path,name):
    wb=load_workbook(path,read_only=True,data_only=True)
    rows=list(wb[name].values)[1:]
    wb.close()
    return rows

ids={k:[str(v) for v in row if v!=None] for _,k,*row in sheet(root/'data/역번호.xlsx','운행계통')}
ids={str(k):v for k,v in ids.items()}
gtx=[list(row[2:]) for row in sheet(root/'data/역번호.xlsx','운행계통') if row[0]=='GTX-A']
numbers=dict(zip('abcdefghijklmn','I1 I2 K_G SU A G SB KK S U EV UI GG SL'.split()))
reg={k:ids[v] for k,v in numbers.items()}
reg.update(jD=ids['U']+['임시'],p=ids['IM'],c=ids['K_G'][3:-1]+ids['K_J'],cS=ids['K_G'][3:23]+ids['K_SE'][1:],
           cD=ids['K_G'][1::-1],cN=ids['K_G'][3:0:-1],fG=ids['G_GW']+ids['G'][4:],
           o=gtx[0][:5],oS=gtx[1][:4])
path=Path('native/assets/data/seoul.json')
db=json.loads(path.read_text())
for key,route in db.items():
    if key[1:].isalpha():
        numbers=reg[key[1:]]
        assert len(numbers)==len(route['stops']),(key,len(numbers),len(route['stops']))
        for label,code in zip(route['stops'],numbers):label[0]=str(code)

def tracks(row):
    cells=[]
    for v in row[2:]:
        t=str(v or '').strip()
        if not t or t.startswith('link'):continue
        if t=='platform':cells.append('P')
        elif '대피' in t:cells.append('S')
        elif 'local' in t:cells.append('L')
        elif 'express' in t or '1000~1499' in t:cells.append('X')
        elif 'default' in t:cells.append('T')
        else:cells.append('R')
    return ''.join(cells)

# Compact layout signature in the diagram's column order. R regular road,
# P platform, L local, X express, S refuge, T other railway.
layouts={}
for book in sorted((root/'map').rglob('*.xlsx')):
    if '배선도' not in book.name and book.parent.name!='components':continue
    for row in sheet(book,'station'):
        if row[0] is None or not row[1]:continue
        code=str(row[0])
        sig=tracks(row)
        if 'P' not in sig:continue
        name=str(row[1]).split()[0].replace('지하서울역','서울역').replace('지하청량리','청량리')
        if name=='서울':name='서울역'
        layouts[code,name]=sig
found=Counter()
for k,r in db.items():
    r['sections']=[]
    for code,name,en in r['stops']:
        sig=layouts.get((code,name),'')
        if sig:found[k]+=1
        r['sections'].append(sig)
print('Cross sections',sum(found.values()),found)
path.write_text(json.dumps(db,ensure_ascii=False,separators=(',',':')))
