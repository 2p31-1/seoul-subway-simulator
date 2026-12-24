import type {Batch} from './geometry.ts'
import {vergeLand} from './verge.ts'

// Office blocks of black glass between pale piers on the right just after
// Uijeongbu City Hall, towards the U Line stop at Uijeongbu (front views
// 54907-54910 and BxtZRlTuhHQ 1095 s). The map has nothing here. Distances
// from City Hall, widths and heights are read from the pictures by eye.
type Tower={from:number,to:number,offset:number,deep:number,top:number,bays:number,crown?:number}
const towers:Tower[]=[
  {from:204,to:244,offset:17,deep:24,top:14,bays:5,crown:25},
  {from:256,to:286,offset:18.5,deep:20,top:12.5,bays:4}
]
const stone=0xc9c7bf,glass=0x1d262c

export function ulineTowers(b:Batch,a:number,z:number){
  const c=b.course
  if(!c.line.code.startsWith('Kj'))return
  const st=c.stations.find(s=>s.stop.name==='의정부시청')
  if(!st)return
  const way=-c.dir,land=vergeLand.get(c)
  for(const t of towers){
    const mid=(t.from+t.to)/2,d=st.d+way*mid
    // Each block belongs to the section that holds its middle.
    if(d<a||d>=z)continue
    const right=way*c.layoutSign(d),x=(v:number)=>right*(t.offset+v),long=t.to-t.from,p=b.coord(d,x(t.deep/2),0)
    if(land?.street?.(p.x,p.z)||(land?.roofAt?.(p.x,p.z)??-Infinity)>-Infinity)continue
    const base=(land?.ground?.(p.x,p.z)??p.y-9)-p.y-.6
    const box=(key:string,u:number,v:number,lo:number,hi:number,along:number,deep:number,color:number)=>
      b.box(key,d+way*u,x(v),(lo+hi)/2,deep,hi-lo,along,color)
    box('paint',0,t.deep/2,base+4,t.top-1.6,long-.8,t.deep-.8,glass)
    box('base',0,t.deep/2,base,base+4,long,t.deep,0x8f8d86)
    box('base',0,t.deep/2,t.top-1.6,t.top,long+.4,t.deep+.4,stone)
    for(let i=0;i<=t.bays;i++){
      const u=(i/t.bays-.5)*(long-1)
      for(const v of [.1,t.deep-.1])box('base',u,v,base,t.top-1.6,1,.9,stone)
    }
    for(const e of [-1,1])for(const v of [.33,.66])box('base',e*(long/2-.1),t.deep*v,base,t.top-1.6,.9,1,stone)
    // Floor lines behind the glass read as thin dark bands.
    for(let y=base+7.6;y<t.top-2.4;y+=3.6)box('steel',0,t.deep/2,y-.12,y+.12,long-.7,t.deep-.7,0x39454c)
    if(t.crown!==undefined){
      box('base',long*.12,t.deep*.55,t.top,t.crown,long*.55,t.deep*.62,0xb8b7b0)
      for(let y=t.top+1.6;y<t.crown-1;y+=3)box('paint',long*.12,t.deep*.55,y,y+1.5,long*.55+.1,t.deep*.62+.1,0x33434c)
    }
  }
}
