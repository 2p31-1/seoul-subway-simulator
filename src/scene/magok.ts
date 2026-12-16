import * as T from 'three'
import type {Batch} from './geometry.ts'
import {skylineFog} from './seoul-landmarks.ts'
import {gapAt} from './way.ts'

// The two OSM motorway carriageways cross the Han about 1.4 km west of
// Magok. Keep their existing plan view and lift the distant deck above
// the floodplain. Only the five central spans have dedicated supports.
const centreX=-13417,centreZ=-2426,heading=Math.atan2(132,-129)
const dx=Math.sin(heading),dz=Math.cos(heading)
export function banghwaDeck(row:number[]){
  const [x,z,u,v,w,bridge,,,motorway]=row
  if(!bridge||!motorway||w<9||Math.abs(x-centreX)>600||Math.abs(z-centreZ)>600)return
  if(Math.abs((x-centreX)*dz-(z-centreZ)*dx)>40)return
  const at=(a:number,b:number)=>(a-centreX)*dx+(b-centreZ)*dz
  const a=at(x,z),b=at(u,v)
  const height=(s:number)=>22-Math.max(0,Math.abs(s)-310)*.018
  return {y:height(a),end:height(b),truss:Math.abs((a+b)/2)<270}
}

// Banghwa's 78 + 102 + 180 + 102 + 78 m arch truss. The rise, ribs and
// illumination are visual estimates. Road Association photo and CODIL report:
// https://www.kroad.or.kr/journal/170th_06road_essay.pdf
// https://www.codil.or.kr/filebank/original/RK/OTKHRK500026/OTKHRK500026.pdf
function banghwa(b:Batch){
  // At 1.4 km, local track fog used to erase most of the red arch and
  // its supports. Keep their material properties and share the same
  // weather-dependent attenuation as the distant Han bridges.
  const finish=(key:string)=>{
    const id='Banghwa '+key
    if(!b.kit?.has)return key
    if(!b.kit.has(id)){
      const m=b.kit.material(key).clone()
      m.customProgramCacheKey=()=> 'banghwa'
      m.onBeforeCompile=shader=>{
        shader.fragmentShader=shader.fragmentShader.replace('#include <fog_fragment>',skylineFog)
      }
      b.kit.set(id,m)
    }
    return id
  }
  const paint=finish('paint'),cement=finish('cement'),strip=finish('strip'),steel=finish('steel')
  const point=(s:number,x:number,h:number)=>new T.Vector3(centreX+s*dx+x*dz,h,centreZ+s*dz-x*dx)
  const red=0xcf4026
  for(const d of [-270,-192,-90,90,192,270]){
    const p=point(d,0,0)
    b.block(cement,p.x,10,p.z,16,15,4.5,0x908e83,heading)
    b.block(cement,p.x,18.8,p.z,25,3,5,0xb0afa6,heading)
  }
  for(const side of [-1,1]){
    const x=side*11.8
    const lower=(s:number)=>15+39*Math.max(0,1-(s/93)**2)
    const upper=(s:number)=>24+38*Math.max(0,1-(s/121)**2)
    for(let i=0;i<60;i++){
      const a=i*9-270,z=a+9
      const lo=point(a,x,lower(a)),hi=point(a,x,upper(a))
      const next=point(z,x,upper(z)),foot=point(z,x,lower(z))
      b.rod(paint,hi,next,.93,red,1.45)
      b.rod(paint,lo,foot,.78,red,1.32)
      b.rod(paint,i%2?lo:hi,i%2?next:foot,.44,red,.73)
      b.rod(strip,point(a,x+side*.82,upper(a)),point(z,x+side*.82,upper(z)),.26,0xff5629,.36)
      if(Math.abs(a)<90){
        b.rod(steel,point(a,x,22),lo,.18,0x803f31,.27)
        if(side===1&&i%2===0)b.rod(paint,hi,point(a,-x,upper(a)),.53,red,1.06)
      }
    }
  }
}

// 10.7 m slab and below-deck Warren truss. Only the crossing length and
// longest span are published. The subdivision and member sizes are estimates.
// https://encykorea.aks.ac.kr/Article/E0081085
// https://info.korail.com/info/selectBbsNttView.do?bbsNo=467&key=1445&nttNo=13924
export function magokBridge(b:Batch,start:number,end:number){
  const c=b.course
  const fromSouth=(metres:number)=>c.dir===1?end-metres:start+metres
  const horizontal=(s:number)=>gapAt(c,s)/2
  // A continuous slab hides the ballast and sleepers below the fasteners.
  // Match the banking applied to both rails by the track renderer.
  for(const shift of [()=>0,(d:number)=>gapAt(c,d)]){
    b.sweep('cement',start,end,[[-1.52,-.31],[-1.35,-.143],[1.35,-.143],[1.52,-.31]],0xa19b8f,2,2,shift,undefined,true)
  }
  const widths=[...Array<number>(6).fill(293/6),65,...Array<number>(8).fill(120),65,...Array<number>(20).fill((end-start-1383)/20)]
  let offset=0
  for(const [i,width] of widths.entries()){
    const truss=i>=6&&i<16
    const a=fromSouth(offset),x=horizontal(a),y=c.frame(a).y
    const depth=truss||i===16?8.2:3.35
    const h=Math.max(1,y-depth-1)
    b.box('cement',a,x,-depth-.37,10.4,1.06,3.6,0xb1b1a9)
    b.box('column',a,x,-depth-.85-h/2,6.5,h,2.7,0xaca9a1)
    if(truss||i===16){
      b.box('cement',a,x,5.7-y,9.4,1.48,5.3,0x7a786f)
      for(const side of [-1,1])b.pole('cement',a,x+side*3.16,-depth-.85-h/2,1.35,h,0xa6a6a1)
      // Adjacent spans share one end post and bearing shoe per chord.
      for(const side of [-1,1]){
        const chord=x+side*4.22
        b.box('paint',a,chord,-4.8,.88,6.1,.78,0x809fad)
        b.box('steel',a,chord,-7.94,1.52,.62,1.86,0x506878)
      }
      if(i===6||i===16)b.box('cement',a,x,-5.61,7.72,4.94,2.8,0x9d9b97)
    }
    const count=truss?12:5
    for(let k=0;k<count;k++){
      const s=fromSouth(offset+k*width/count),t=fromSouth(offset+(k+1)*width/count)
      const p=horizontal(s),q=horizontal(t)
      b.box('cement',(s+t)/2,(p+q)/2,-1.24,10.7,.67,width/count+.16,0xb2aca0)
      for(const side of [-1,1]){
        const left=p+4.22*side,right=q+4.22*side
        const beam=(y0:number,y1:number,r:number,w:number,col:number)=>
          b.rod('paint',b.coord(s,left,y0),b.coord(t,right,y1),r,col,w)
        if(!truss){beam(-2.3,-2.3,.92,1.61,0x7f9ba8);continue}
        const bottom=(n:number)=>-8.12+2.46*Math.sin(Math.PI*n/count)
        beam(-1.87,-1.87,.45,.99,0x92b4c4)
        beam(bottom(k),bottom(k+1),.47,1.08,0xabc7d4)
        beam(k%2?bottom(k):-1.87,k%2?-1.87:bottom(k+1),.4,.68,0x99bccc)
        if(k%2){
          // Lower-node gussets frame the transverse ties.
          b.box('paint',s,left,bottom(k)+.12,1.26,1.36,1.52,0x789aaa)
          if(side===1)b.rod('steel',b.coord(s,left,bottom(k)),b.coord(s,p-4.22,bottom(k)),.32,0x607d8b,.61)
        }
      }
    }
    offset+=width
  }
  banghwa(b)
  return b.finish()
}
