import type {Course,Platform} from '../course.ts'
import {stationHall} from './concourse.ts'
import type {Batch} from './geometry.ts'
import {underpassDrop} from './platform-access.ts'

// Line 2's 3F side platforms descend to a 2F concourse. The station
// diagram shows two wider stair halls linked by a narrower passage.
// Longitudinal dimensions are estimates, relative to the platform centre.
export const konkuk=(c:Course,st:Platform)=>c.line.code==='K2'&&st.stop.code==='212'
export const konkukAccess=(st:Platform)=>[st.d-40,st.d+40]
export const hallHalf=74
export const hallBase=-5.12

export function konkukHall(b:Batch,st:Platform,lo:number,hi:number,f:number){
  const mid=(lo+hi)/2,floor=f-underpassDrop,top=-1.36
  const section=(a:number,z:number,inset:number)=>{
    const left=lo+inset,right=hi-inset
    b.sweep('cement',a,z,[[left,top],[left,hallBase],[right,hallBase],[right,top]],0xbab9b3,2)
    // The ticket hall lays its own floor (bridge-hall.ts).
    const hall=stationHall(st),from=hall?Math.min(z,Math.max(a,hall.a-.05)):z,to=hall?Math.min(z,Math.max(a,hall.z+1.75)):z
    for(const [u,v] of [[a,from],[to,z]])if(v-u>.01)b.sweep('granite',u,v,[[left,floor],[right,floor]],0xccccca,2)
    for(const x of [left,right]){
      const side=x<mid?-1:1
      b.sweep('steel',a,z,[[x+side*.03,-2.04],[x+side*.03,-3.85]],0x486068)
      for(let d=a;d<z;d+=1.8)b.box('base',d,x+side*.06,-2.95,.09,1.87,.09,0xbac0bc)
    }
  }
  const a=st.d-hallHalf,z=st.d+hallHalf,inset=3
  section(a,st.d-24,0)
  section(st.d-24,st.d+24,inset)
  section(st.d+24,z,0)
  for(const side of [-1,1]){
    const y=(top+hallBase)/2,h=top-hallBase
    b.box('base',st.d+side*hallHalf,mid,y,hi-lo,h,.15,0xbab9b3)
    for(const x of [lo+inset/2,hi-inset/2])
      b.box('base',st.d+side*24,x,y,inset,h,.15,0xbab9b3)
  }
}

// Platform footage, plans and limits of the estimates in docs/seoul-elevated-platforms.md.
// A continuous ridge light sits between the two pitched halves of the roof.
export function konkukRoof(b:Batch,a:number,z:number,gap:number){
  const mid=gap/2
  b.sweep('glass',a,z,[[mid-1.12,7.56],[mid+1.12,7.56]],0xd9e9ee)
  for(const s of [-1,1])b.sweep('lamp',a,z,[[mid+s*.99,7.51],[mid+s*1.1,7.51]],0xf4efe0)
  for(let d=a;d<=z;d+=3)b.box('steel',d,mid,7.52,2.31,.09,.081,0x848881)
}

export function konkukSide(b:Batch,a:number,z:number,gap:number,x:number,s:number,f:number,
  panel=0xc7d8c9,roof=0x454649,rib=0xb5b3a5){
  const inner=x-s*.095,ridge=gap/2+s*1.12,eave=x+s*.21
  // The slab ends on x. Clad it 30 mm proud so the two faces do not flicker.
  const face=x+s*.03
  b.sweep('base',a,z,[[face,-1.33],[face,f+1.02],[inner,f+1.02],[inner,f]],panel)
  b.sweep('glass',a,z,[[x,f+1.02],[x,4.01]],0xb0ccce)
  b.sweep('paint',a,z,[[inner,f+1.46],[inner,f+1.68]],0x347959)
  b.sweep('paint',a,z,[[x,4.01],[x,4.57]],0xd6d2bb)
  b.sweep('base',a,z,[[x,4.57],[x,5.78]],0x47403e)
  for(let i=0;i<10;i++){
    const y=4.6+i*.115
    b.sweep('paint',a,z,[[inner,y],[x,y+.07]],0x71655e)
  }
  for(const h of [f+.066,f+1.02,4.01,4.57])
    b.sweep('steel',a,z,[[inner-s*.018,h-.034],[inner-s*.018,h+.034],[x,h+.034]],0x676863)
  b.sweep('base',a,z,[[eave,5.7],[ridge,7.56],[ridge,7.71],[eave,5.85],[eave,5.7]],roof)
  for(let i=0;i<=7;i++){
    const u=eave+(ridge-eave)*i/7,y=5.7+1.86*i/7
    b.sweep('paint',a,z,[[u-.05,y],[u-.05,y-.16],[u+.05,y-.16],[u+.05,y]],rib)
  }
  const count=Math.ceil((z-a)/1.5)
  for(let i=0;i<=count;i++){
    const d=a+(z-a)*i/count,main=i%4===0
    b.box('steel',d,x-s*.033,2.99,.092,3.19,.052,0x87887e)
    if(!main)continue
    b.box('paint',d,inner,(f+5.68)/2,.18,5.68-f,.19,0x578476)
    b.rod('paint',b.coord(d,x,5.56),b.coord(d,ridge,7.4),.105,rib,.187)
  }
}

// The short gates have no full-width lintel. The moving leaves retain the
// standard train door centres and the same slide groups as the full gates.
export function konkukDoors(b:Batch,positions:number[],x:number,s:number,f:number,width:number,a:number,z:number,
  warning?:string,leaves?:[Batch,Batch]){
  const ivory=0xe9e9e3,yellow=0xe5ca84,glass=0x887d72
  const fixed=(l:number,r:number)=>{
    const n=Math.ceil((r-l)/1.29),pane=x-s*.044
    for(let i=0;i<n;i++){
      const length=(r-l)/n,d=l+(i+.5)*length
      if(length<.1)continue
      b.box('paint',d,pane,f+.175,.096,.35,length,ivory)
      b.box('glass',d,pane,f+.956,.032,1.212,length-.065,glass)
      b.box('paint',d,pane,f+1.592,.09,.068,length,ivory)
      b.box('paint',d-length/2+.033,pane,f+.95,.085,1.25,.065,ivory)
      b.box('rubber',d,pane,f+.044,.109,.088,length,0x303334)
    }
  }
  let cursor=a
  for(const d of positions){
    fixed(cursor,d-width/2)
    cursor=d+width/2
    for(const o of [-1,1]){
      const leaf=leaves?.[o<0?0:1]??b,mid=d+o*width/4,px=x+s*.063,len=width/2-.01
      leaf.box('glass',mid,px,f+.897,.03,1.21,len,glass)
      leaf.box('paint',mid,px,f+.166,.058,.27,len,yellow)
      leaf.box('paint',mid,px,f+1.506,.052,.037,len,yellow)
      leaf.box('rubber',d+o*.024,px,f+.771,.057,1.49,.042,0x24272a)
      if(warning)for(const k of [-1,1])leaf.face(warning,mid,px+k*.021,f+1.327,.69,.206,k*Math.PI/2)
      b.box('paint',d+o*(width/2+.045),x,f+.816,.212,1.632,.09,ivory)
      b.box('light',d+o*(width/2+.045),x,f+1.639,.152,.024,.076,0xe7b451)
    }
  }
  fixed(cursor,z)
}
