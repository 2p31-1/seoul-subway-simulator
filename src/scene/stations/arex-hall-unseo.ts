import {bar,front,ground,mass,panel,pillar,sheet,title,type Spot} from './arex-hall-parts.ts'
import type {Shed} from './arex-parts.ts'
import {unseoHeight} from './arex-unseo.ts'

// Unseo headhouse, on the town side. A ribbed silver roof falls from the shed
// to two low points on the plaza and leaves an arched front between them.
// The 2010 aerial view and front photos give the shape. Sizes are estimates
// fitted to the building outline and exit 1 of OpenStreetMap.
const reach=31,silver=0xb9bfc3
const edge=(t:number)=>25+12.5*(t/reach)**2
export function unseoHall(s:Shed,hi:number){
  // The roof leaves the shed near its skylight, not at the wall: photo 42749.
  const eave=hi+.1,y0=ground(s,0,33),from=eave-3.4,peak=unseoHeight(s,from)+.16
  const crest=(q:number)=>peak-(peak-y0-.7)*((q-from)/(37.5-from))**1.5
  const roof=(t:number,u:number):Spot=>{
    const q=from+(edge(t)-from)*u
    return [t*(.8+.2*u),q,crest(q)]
  }
  const n=20,m=7
  sheet(s,'base',n,m,(i,j)=>roof(-reach+2*reach*i/n,j/m),silver)
  for(let i=0;i<=2*n;i++){
    const t=-reach+reach*i/n
    for(let j=0;j<m;j++){
      const a=roof(t,j/m),b=roof(t,(j+1)/m)
      bar(s,[a[0],a[1],a[2]+.04],[b[0],b[1],b[2]+.04],.035,0x9ba3a8)
    }
  }
  // Deep white rim along the arch and down both flanks.
  for(let i=0;i<n;i++){
    const a=roof(-reach+2*reach*i/n,1),b=roof(-reach+2*reach*(i+1)/n,1)
    panel(s,'base',a,b,[b[0],b[1],b[2]-.55],[a[0],a[1],a[2]-.55],0xd7dadb)
  }
  for(const k of [-1,1])for(let j=0;j<m;j++){
    const a=roof(k*reach,j/m),b=roof(k*reach,(j+1)/m)
    const foot=(p:Spot)=>p[1]>hi?y0:Math.min(p[2],unseoHeight(s,p[1]))
    panel(s,'glass',a,b,[b[0],b[1],foot(b)],[a[0],a[1],foot(a)],0x7fa9a4)
    panel(s,'base',a,b,[b[0],b[1],b[2]-.4],[a[0],a[1],a[2]-.4],0xd7dadb)
  }
  // Green-tinted clerestory under the arch, louvred across.
  const wall=24.4,wide=20
  for(let i=0;i<10;i++){
    const t=-wide+i*wide/5,q=t+wide/5
    const top=(at:number)=>crest(wall)-.1-.012*Math.abs(at)
    panel(s,'glass',[t,wall,y0+3.9],[q,wall,y0+3.9],[q,wall,top(q)],[t,wall,top(t)],0x6f9c98)
    for(let y=y0+4.6;y<top(t)-.2;y+=.7)mass(s,'paint',t+wide/10,wall+.06,y,.12,.07,wide/5,0xc6ced0)
    mass(s,'paint',t,wall,(y0+3.9+top(t))/2,.12,top(t)-y0-3.9,.08,0xc6ced0)
  }
  // Low entrance hall with its own curved roof.
  const face=33.4
  sheet(s,'base',10,3,(i,j)=>{
    const t=-18+36*i/10
    return [t,wall+(face+1.5-wall)*j/3,y0+4.55-.65*j/3-.7*(t/18)**2]
  },0xc3c9cb)
  for(let i=0;i<10;i++){
    const t=-18+3.6*i,y=(at:number)=>y0+3.9-.7*(at/18)**2
    panel(s,'base',[t,face+1.5,y(t)],[t+3.6,face+1.5,y(t+3.6)],[t+3.6,face+1.5,y(t+3.6)-.42],[t,face+1.5,y(t)-.42],0xe1e3e3)
  }
  front(s,-15.6,15.6,face,y0,y0+3.05,1.3,0x5f7f80,0x737b7e)
  for(const k of [-1,1]){
    panel(s,'glass',[k*15.6,wall,y0],[k*15.6,face,y0],[k*15.6,face,y0+3.05],[k*15.6,wall,y0+3.9],0x5f7f80)
    for(const t of [4.4,12.8])pillar(s,'paint',k*t,face+1,y0,y0+3.4,.24,0xe0e1de)
  }
  mass(s,'granite',0,(wall+face)/2+1.6,y0-.2,face-wall+3.4,.44,34,0xb8b8b2)
  // The name stands on the roof, right of the arch: photos 20268 and 46911.
  const at=28.2
  title(s,20.6,at,crest(at)+1.55,8,1)
  for(const t of [16.9,19.4,21.8,24.3]){
    bar(s,[t,at-.06,crest(at)-.1],[t,at-.06,crest(at)+2.3],.04,0x3d4a58)
    bar(s,[t,at-1.3,crest(at-1.3)],[t,at-.06,crest(at)+1.9],.03,0x3d4a58)
  }
  for(const h of [.7,2.35])bar(s,[16.5,at-.06,crest(at)+h],[24.7,at-.06,crest(at)+h],.035,0x3d4a58)
}
