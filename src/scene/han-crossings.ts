import type {Course} from '../course.ts'

type Anchor=[x:number,z:number,y:number]

// Lateral offsets of the carriageway centre from the end-to-end chord.
// These bends keep the independent road tiles aligned with the long deck
// without generating a separate box for every OSM vertex.
const bends:Record<string,[number,number][]>={
  '방화대교':[[0,18],[.11,1],[.244,1],[.756,1],[.85,1],[1,22]],
  '가양대교':[[0,3],[.64,-14],[1,-17]],
  '월드컵대교':[[0,-6],[.18,8],[.83,34],[1,19]],
  '양화대교 북단':[[0,-15],[.36,-5],[1,0]],
  '양화대교 남단':[[0,0],[.17,16],[.44,12],[1,0]],
  '서강대교':[[0,0],[.11,-7],[1,8]],
  '원효대교':[[0,6],[.81,20],[.92,14],[1,4]],
  '동작대교':[[0,0],[.125,-29],[.2,-39],[1,0]],
  '광진교':[[0,0],[1,-11]],
}

// The plan follows OSM bridge polygons and, on divided crossings, the
// centre between the two roadways. End elevations, widths, pier counts
// outside Hangang and the colours sampled from photographs are estimates.
// Coordinates are in the same projected metres as seoul-streets.bin.
// Seoul night lighting photographs: https://news.seoul.go.kr/safe/archives/852
// Olympic pylon and cable count: https://culture.seoul.go.kr/night/sub/viewSpot/view.do?viewId=69
// World Cup pylon: https://encykorea.aks.ac.kr/Article/E0081089
// Hannam and Dongho underside: https://ipbg1.tistory.com/6882402
function crossing(name:string,way:number,a:Anchor,b:Anchor,width:number,spans:number,
                  colour:number,light:number,rail?:string){
  const length=Math.hypot(b[0]-a[0],b[1]-a[1])
  const dx=(b[0]-a[0])/length,dz=(b[1]-a[1])/length
  const curve=bends[name]?.map(([f,q])=>({d:length*f,q}))
  return {name,way,a,b,width,spans,colour,light,rail,length,dx,dz,curve,
    x:(a[0]+b[0])/2,z:(a[1]+b[1])/2}
}
export type HanSpan=ReturnType<typeof crossing>
export function deckOffset(s:HanSpan,d:number){
  const points=s.curve
  if(!points)return 0
  for(let i=1;i<points.length;i++){
    const a=points[i-1],b=points[i]
    if(d<=b.d)return a.q+(b.q-a.q)*Math.max(0,(d-a.d)/(b.d-a.d))
  }
  return points[points.length-1].q
}

// A rail code denotes a crossing with a separate full-detail model when
// actually driving that route. The Banghwa arch is part of the Magok model.
export const hanSpans=[
  crossing('행주대교',972539088,[-14435,-4150,21],[-15305,-2976,21],37,20,0x61726e,0xffc269),
  crossing('방화대교',915373633,[-12981,-2852,22],[-13846,-2007,22],30,15,0xc84627,0xff6921,'Ke'),
  crossing('마곡대교',1025707743,[-11479,-2680,20.2],[-12565,-1098,16],12,19,0x5d7884,0x9fbbdb,'Ke'),
  crossing('가양대교',972539089,[-9886,-1127,22],[-10814,396,21],38,21,0x748371,0xffaf57),
  crossing('월드컵대교',153042830,[-7980,552,22],[-8465,1845,24],39,16,0x677779,0xa8d3ee),
  crossing('성산대교',972539091,[-7371,916,20],[-7982,2185,20],28,17,0xaf492d,0xfb8e39),
  crossing('양화대교 북단',872068120,[-6140,2087,21],[-6577,2552,19],37,9,0x809195,0xbee5ff),
  crossing('양화대교 남단',872068120,[-6577,2552,19],[-7045,3275,22],37,13,0x758983,0xb8e8fc),
  crossing('당산철교',1025707744,[-5820,2119,13],[-6601,3367,21],12,27,0x758b8a,0xffb259,'K2'),
  crossing('서강대교',875036744,[-4136,2152,22],[-4940,3722,22],34,19,0x748689,0x3b4343),
  crossing('마포대교',872068121,[-3127,3174,21],[-4243,4046,21],44,24,0x69767b,0xffcf7c),
  crossing('원효대교',875036745,[-2304,3969,20],[-3732,4925,20],21,18,0x9f9e8d,0xffce80),
  crossing('한강철교',880050988,[-1910,4696,23.5],[-2644,5530,24.9],58,18,0x667e77,0xffdfb4,'K1'),
  // The 2024 Seoul repair drawing separates the 19 Gerber spans from
  // the six tied arch spans. Keep the dry land on Nodeulseom between them.
  // https://www.g2b.go.kr/pn/pnp/pnpe/UntyAtchFile/downloadFile.do?bidPbancNo=20240220878&bidPbancOrd=000&fileSeq=24&fileType=&prcmBsneSeCd=07#page=3
  crossing('한강대교 북단',65370732,[-1458,4890,20],[-1655,5308,19],42,19,0x5e6e6d,0xffc98b),
  crossing('한강대교 남단',65370689,[-1735,5451,19],[-1923,5783,20],45,6,0x546b73,0xffcf82),
  crossing('동작대교',870733632,[467,5310,16],[215,6712,23.6],41,32,0x3688ac,0xb2e8ff,'K4'),
  crossing('반포대교',1085504592,[1444,5220,22],[1790,6113,22],29,20,0x68818a,0xb6ddfd),
  crossing('한남대교',870733633,[2835,3963,30.4],[3417,4750,23],50,27,0x659747,0xffc16b),
  crossing('동호대교',972539092,[3535.37,2807.03,28.4],[4146,3914,17.2],32,21,0x6ea4b5,0xffbd68,'K3'),
  crossing('성수대교',1042090895,[5119,2604,24],[4970,3758,23],36,11,0x9b422b,0xff7526),
  crossing('영동대교',842101798,[7190,3561,22],[6802,4422,21],27,19,0x497e76,0x46b4ff),
  crossing('청담대교',1042090896,[7813,3907,28.2],[7468,4840,22.6],26,21,0x658c7c,0x71d494,'K7'),
  crossing('잠실대교',724657098,[9748,4137,22],[10424,5232,22],36,26,0x587f72,0x83d689),
  crossing('잠실철교',1025707747,[10398,3581,24.6],[10967,4698,22.4],23,30,0x557b78,0xebd6ac,'K2'),
  crossing('올림픽대교',1050460798,[10773,3109,23],[11565,4081,23],36,18,0x848985,0xf4fcff),
  crossing('천호대교',872068122,[11400,2400,23],[12490,2785,23],39,21,0x71817d,0xb0d4ff),
  crossing('광진교',1081790248,[11563,2203,24],[12449,2560,24],23,20,0x6a9484,0x89cf60),
  crossing('구리암사대교',875036747,[13282,-812,23],[13931,120,24],37,16,0x858985,0xc4e3ff)
]

// Only major roads over the river. In particular, keep underpasses and
// waterfront ramps crossing the bridge at an oblique angle.
const cells=new Map<number,HanSpan[]>()
const key=(i:number,j:number)=>i*512+j
for(const span of hanSpans){
  if(['한강철교','마곡대교','당산철교'].includes(span.name))continue
  const {a,b}=span
  for(let i=Math.floor((Math.min(a[0],b[0])-76)/512);i<=Math.floor((Math.max(a[0],b[0])+76)/512);i++)
    for(let j=Math.floor((Math.min(a[1],b[1])-76)/512);j<=Math.floor((Math.max(a[1],b[1])+76)/512);j++){
      const k=key(i,j),list=cells.get(k)??[]
      list.push(span);cells.set(k,list)
    }
}
function roadSpan(row:number[],c:Course){
  const [x,z,u,v,w,bridge]=row
  if(!bridge||w<5)return
  const cx=(x+u)/2,cz=(z+v)/2
  const candidates=cells.get(key(Math.floor(cx/512),Math.floor(cz/512)))
  if(!candidates)return
  const length=Math.hypot(u-x,v-z)
  for(const s of candidates){
    if(s.rail===c.line.code)continue
    if(Math.abs((u-x)*s.dx+(v-z)*s.dz)<length*.973)continue
    const a=(cx-s.x)*s.dx+(cz-s.z)*s.dz,q=(cz-s.z)*s.dx-(cx-s.x)*s.dz
    if(Math.abs(a)>s.length/2||Math.abs(q-deckOffset(s,a+s.length/2))>s.width*.5+1)continue
    return s
  }
}

export function farBridgeDeck(row:number[],c:Course){
  return !!roadSpan(row,c)
}

export function deckLevel(span:HanSpan,t:number){
  // Match the dedicated motorway profile on AREX, even where an
  // adjacent line loads the same approaches without its bridge model.
  if(span.name==='방화대교')return 22-Math.max(0,Math.abs(t-.5)*span.length-310)*.018
  return span.a[2]+(span.b[2]-span.a[2])*t
}

// The riverbed DEM has no deck height. Preserve it for land and use the
// projected deck as a lower bound for traffic in the bridge corridor.
// Existing road-grade propagation runs on both banks of each crossing.
export function hanDeckFloor(c:Course,row:number[],x:number,z:number){
  const span=roadSpan(row,c)
  // Magok handles Banghwa traffic in RoadGrade. The far silhouette
  // must not propagate its motorway lift through unrelated courses.
  if(!span||span.name==='방화대교')return
  const t=((x-span.a[0])*span.dx+(z-span.a[1])*span.dz)/span.length
  return deckLevel(span,Math.min(1,Math.max(0,t)))
}

// The flanking Dongho-ro carriageways along Oksu station have to stay
// level with the Line 3 concourse. Use the OSM 97537663/97537665 nodes,
// excluding the Gangbyeon expressway and its ramps below.
const oksu = new Set([
  '3429,2587','3435,2612','3444,2639','3453,2666','3466,2704','3484,2745',
  '3502,2777','3519,2810','3548,2808','3527,2770','3505,2728','3491,2697',
  '3486,2684','3472,2645','3465,2622','3456,2584'
])
export function donghoApproach(c:Course,row:number[],x:number,z:number){
  if(x<3420||x>3620||z<2580||z>2910||!row[5])return
  if(oksu.has(x+','+z))return 28.4
  if(c.line.code==='Kc'&&roadSpan(row,c)?.name==='동호대교')return hanDeckFloor(c,row,x,z)
}

// OSM roads either side of the Oksu stairs. The raw DEM also includes
// the station overhead, especially when seen from the Gyeongwon line.
// Tie all four street ends to the modelled entrance apron and ease the
// approach from the west. The 13.3 m level is a visual estimate.
export function hallimLevel(row:number[],x:number,z:number){
  if(row[5]||x<3405||x>3588||z<2686||z>2738)return
  if(x===3435&&z===2738)return 15.35
  if(x===3405&&z===2688)return 15.5
  if(x===3435&&z===2708)return 14
  if(x===3448&&z===2686)return 13.65
  if(x===3455&&z===2703||x===3461&&z===2719||x===3468&&z===2731||x===3507&&z===2723)return 13.3
  if(x===3548&&z===2717)return 13
  if(x===3588&&z===2711)return 12.8
}

// The two 14 m carriageways on Ttukseom-ro occupy the full short span
// on the west. Support it from the shoulder and the Dongho abutment.
// Measure along the approach from the station end. Line 3 moves the
// other end by up to 13 m to align with the active bridge.
export function donghoPier(row:number[],length:number){
  const [x,z,u,v]=row
  if(x===3466&&z===2704&&u===3484&&v===2745)return 13.5
  if(x===3519&&z===2810&&v>2820)return null
  if(x===3502&&z===2777&&u===3519&&v===2810)return 28
  if(u===3527&&v===2770&&x>3545&&z>2800)return length-12
  return length*.5
}
