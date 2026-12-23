import type {Platform} from '../course.ts'
import type {Batch} from './geometry.ts'
import {railBank,railFoot} from './rail-ground.ts'
import {hanyangOuter,hanyangSide,hanyangYard} from './hanyang-yard.ts'
import type {Apron} from './openStation.ts'
import {latticed} from './stations/line-sheds.ts'

// Hanyang Univ. at Ansan. OSM 504324535 (brick hall), 842930002
// (platform link), 498614226 (plaza stairs) and 700446438 (road crossing).
// Heights, stairs and cladding are estimated from exterior photographs.
export function hanyangPlatform(b:Batch,st:Platform,a:number,z:number,lo:number,hi:number,aprons:Apron[]){
  const c=b.course,dir=c.dir,mid=(lo+hi)/2
  const at=(t:number)=>st.d+dir*t,x=(u:number)=>mid+dir*u
  const grade=(t:number,u:number)=>railFoot(c,at(t),x(u),c.surfaceLevel(at(t))-b.frame(at(t)).y-.8)
  const cream=0xd9d8c8,red=0x944d38,teal=0x437d82,steel=0x8c9b99
  const post=(t:number,u:number,top:number,w:number,l:number,color:number)=>{
    const floor=Math.min(grade(t,u),grade(t-l/2,u),grade(t+l/2,u))
    b.box('cement',at(t),x(u),(floor+top)/2,w,top-floor,l,color)
  }
  // Continue the approach banks under the two outer sidings as well.
  hanyangYard(b,st)
  const sideRoad=mid-hanyangOuter(c,st.d)+hanyangSide(c,st.d,1)
  railBank(b,a,z,()=>mid-sideRoad,()=>mid+sideRoad)
  // The station's simulated running road differs between the two routes.
  // Keep the landings on the plaza and the far sidewalk in both directions.
  const p=b.coord(st.d,mid,0)
  const offset=(p.x+10994.8)*.787-(p.z-28443.85)*.617
  const edgePost=sideRoad+2.55
  const hall=Math.max(edgePost+.55,17.9-offset),outer=Math.max(hall+4.4,29.5-offset)
  const plaza=-62.6-offset,street=71.6-offset
  const west=Math.min(-edgePost-.55,-23.8-offset)
  const center=(hall+west)/2,width=hall-west
  // Covered cross-passage and supports clear the through roads and both sidings.
  b.box('cement',st.d,x(center),7.135,width,.97,16,0x96968e)
  b.box('base',st.d,x(center),9.38,width,3.6,15.8,0x688583)
  b.box('paint',st.d,x(center),11.4,width+.36,.46,16.32,teal)
  for(let j=-3;j<=3;j++)b.box('steel',at(j*2.41),x(center),11.69,width,.13,.28,steel)
  for(const s of [-1,1]){
    const face=at(s*7.96)
    b.box('base',face,x(center),8.05,width,.95,.26,cream)
    b.box('steel',face,x(center),9.71,width,2.36,.12,0x39737b)
    // Projecting sill, high transom and lintel frame the passage glazing.
    b.box('steel',face,x(center),8.53,width,.12,.39,steel)
    b.box('paint',face,x(center),10.32,width,.085,.24,teal)
    b.box('base',face,x(center),11.03,width,.3,.26,cream)
    // Project sunshades over the central glazing only, clear of the wings.
    for(const y of [10.32,10.68])
      b.box('paint',at(s*8.37),mid,y,16.4,.075,.62,teal)
    for(let j=-4;j<=4;j++)
      b.box('steel',at(s*8.32),mid+j*2,10.51,.085,.44,.68,steel)
    for(let u=west+.35;u<hall;u+=1.85)b.box('paint',face,x(u),9.7,.09,2.41,.29,teal)
    for(const t of [-6,6])post(t,s*edgePost,6.7,.85,.89,0xadae9f)
  }
  for(const {left,right} of aprons){
    const q=(left+right)/2,w=right-left
    for(const k of [-1,1])for(const t of [-6.2,6.2]){
      const u=q+k*2.08
      b.box('paint',at(t),u,3.45,.55,6.54,.62,teal)
      b.box('cement',at(t),u,1.11,.66,1.86,.73,cream)
      b.box('steel',at(t),u,2.08,.69,.09,.76,steel)
      b.box('cement',at(t),u,6.39,1.48,.55,1.46,0xaeb1a8)
    }
    // Red roof panels flank the higher stair enclosure. The lattice roof of
    // line 4 is drawn whole, and nothing hangs below it.
    if(!latticed(c,st))for(const k of [-1,1]){
      b.box('paint',at(k*19),q,5.14,w*.77,.23,21.8,0x8e5650)
      for(let j=0;j<5;j++)b.box('steel',at(k*(9.5+j*4.7)),q,5.28,w*.78,.074,.13,0xb89d96)
    }
    for(let t=-st.half+5;t<st.half-4;t+=5){
      if(Math.abs(t)<30)continue
      b.box('base',at(t),q,5.11,w*.86,.071,.11,0x6e7b7d)
    }
  }

  // L-shaped brick station on the Chungjang-ro side. The longer wing
  // straddles the outside road on a high deck, with no posts on the tracks.
  const q=(hall+outer)/2,w=outer-hall
  post(-1.1,q,11.51,w,42.6,red)
  b.box('base',at(-1.1),x(q),11.61,w+.6,.62,43.2,cream)
  for(let t=-20;t<=18;t+=4.6){
    b.box('steel',at(t),x(outer),4.1,.19,11.42,1.87,0x394f56)
    for(const y of [1.2,6.6])b.box('base',at(t),x(outer+.07),y,.16,1.74,1.89,cream)
  }
  const door=grade(8,outer)+.8
  b.box('steel',at(8),x(outer+.12),door+2.1,.24,4.28,6.8,0x284350)
  b.box('base',at(8),x(outer+.89),door+4.29,1.85,.37,7.41,cream)
  for(const k of [-1,0,1])b.box('base',at(8+k*2.34),x(outer+.27),door+1.93,.16,3.94,.13,steel)
  const extension=hall-9.5
  b.box('cement',at(-6.4),x(hall-extension/2),7.15,extension,.98,32.2,0x999a95)
  b.box('base',at(-6.4),x(hall-extension/2),9.51,extension,3.81,32.2,red)
  b.box('base',at(-6.4),x(hall-extension/2),11.61,extension+.13,.62,32.7,cream)
  for(const t of [-15,-6,3]){
    b.box('steel',at(t),x(hall-4),12.38,4.4,1.03,3.7,0x788587)
    for(let j=-2;j<=2;j++)b.box('base',at(t+j*.6),x(hall-4),12.91,4.18,.074,.32,0x444d4d)
  }

  // Entrance 2 descends to the plaza under a blue barrel vault.
  const run=west-plaza,base=grade(6.1,plaza)+.84,rise=7.62-base
  const n=Math.ceil(rise/.17),pitch=run/n
  for(let i=0;i<n;i++){
    const y=base+rise*(i+1)/n
    b.box('cement',at(6.1),x(plaza+pitch*(i+.5)),y-.32,pitch+.006,.64,6.3,0x969b96)
  }
  const slope=dir*Math.atan2(rise,run),length=Math.hypot(rise,run)
  const stair=x((west+plaza)/2),y=(7.62+base)/2
  for(const k of [-1,1]){
    b.box('base',at(6.1+k*3.15),stair,y+.2,length,.93,.21,cream,0,0,slope)
    b.box('steel',at(6.1+k*3.15),stair,y+1.53,length,1.76,.16,0x417b81,0,0,slope)
  }
  for(let j=-6;j<=6;j++){
    const h=3.78-1.31*(j/6)**2
    b.box('paint',at(6.1+j*.5),stair,y+h,length,.45,.54,0x487b97,0,0,slope)
  }
  for(let i=1;i<=5;i++){
    const u=plaza+i*run/5,foot=base+rise*i/5
    for(const k of [-1,1]){
      const t=6.1+k*2.85
      post(t,u,foot,.51,.55,steel)
      b.box('steel',at(t),x(u),foot+1.4,.13,2.87,.11,0xb9c2bc)
    }
    b.box('cement',at(6.1),x(u),foot-.58,.72,.48,6.42,steel)
  }
  post(6.1,plaza-1.15,base,2.45,7.6,0xa5a59f)
  // Follow the plaza terrain independently of the elevated running road.
  const tile=(d:number,u:number)=>railFoot(c,d,u,base-.84)+.88
  const edge=Math.min(x(plaza-2),x(plaza-42))
  const paving=Array.from({length:21},(_,i):[number,number]=>[edge+2*i,0])
  b.sweep('granite',at(6.1)-17,at(6.1)+17,paving,0xe6e1cf,3.6,2,undefined,undefined,false,undefined,0,tile)
  for(const k of [-1,1])b.box('base',at(6.1+k*3.28),x(plaza),base+1.52,.5,3.05,.41,cream)
  b.box('base',at(6.1),x(plaza),base+2.99,.54,.43,7,cream)
  const lift=west-1.95,foot=grade(1,lift)
  post(1,lift,11.11,4,3.62,0x446469)
  for(const k of [-1,1])b.box('steel',at(1+k*1.74),x(lift-2),(11.1+foot)/2,.14,11.1-foot,.15,steel)
  for(let y=9.9;y>foot;y-=2.44)b.box('base',at(1),x(lift-2),y,.13,.13,3.58,steel)

  // The white canopy crosses the road uninterrupted to the far lift.
  const span=street-outer,axis=x((outer+street)/2)
  b.box('cement',at(4.5),axis,.15,span,.72,4.54,0xadafa8)
  for(const k of [-1,1]){
    const t=at(4.5+k*2.16)
    for(const h of [1,1.59])b.box('steel',t,axis,h,span,.091,.083,steel)
    for(let j=1;j<span;j+=2)b.box('steel',t,x(outer+j),1.08,.069,1.13,.071,steel)
    for(let j=0;j<=5;j++)b.box('steel',t,x(outer+span*j/5),1.98,.13,3.12,.12,steel)
  }
  for(let j=0;j<5;j++){
    const u=outer+(j+.5)*span/5
    for(const k of [-1,1]){
      b.box('base',at(4.5),x(u+k*span/20),3.69,span/10,.16,4.8,0xe3e2d3,0,0,-k*dir*.094)
    }
  }
  post(4.5,street,3.63,4.63,4.88,0xb0b3ad)
  b.box('paint',at(4.5),x(street),3.74,5,.25,5.21,cream)
  for(const k of [-1,1]){
    b.box('steel',at(4.5+k*2.47),x(street),.48,3.43,5.84,.09,0x46696f)
    for(const j of [-1,0,1])b.box('base',at(4.5+k*2.53),x(street),.43+j*1.89,3.5,.12,.12,steel)
  }
}
