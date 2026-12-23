import {Batch,HALF,PI} from '../geometry.ts'
import {railFoot} from '../rail-ground.ts'
import {vergeLand} from '../verge.ts'

// Paving and street furniture in front of the surface stations. Colours and
// joints follow photographs of each forecourt. Its extent is estimated and
// stops wherever the map has a carriageway or a service track.

/** Level of the terrain, measured from the rail. */
export const street=(b:Batch,d:number,x:number,fallback=-6)=>railFoot(b.course,d,x,fallback-.8)+.8

type Finish={color:number,joint:number,pitch:number,width:number}
export const pavements:Record<string,Finish>={
  // Pale slabs with dark bands: Eocheon, Wolgot, Hogupo and Songdo.
  slab:{color:0xc6c3bb,joint:0x85847f,pitch:6,width:.6},
  // Brick laid between grey bands: Namdong Induspark, Sari and Yeonsu.
  brick:{color:0xb98a72,joint:0x8b8881,pitch:4,width:.5},
  // Plain ochre blocks without bands: Chodang and Eojeong.
  block:{color:0xb08d6d,joint:0xa68464,pitch:7,width:.4},
  sett:{color:0xbdb29d,joint:0xa79d8a,pitch:5,width:.5}
}

/** Paves d from a to z and x from u to v, following the terrain. */
export function pave(b:Batch,a:number,z:number,u:number,v:number,kind:keyof typeof pavements){
  const {color,joint,pitch,width}=pavements[kind],land=vergeLand.get(b.course)
  if(!land?.ground)return
  const s=Math.sign(v-u),depth=Math.abs(v-u)
  const cuts=(length:number)=>{
    const list=[0]
    for(let q=0;q<length;q+=pitch){
      for(const t of [q+pitch/2,q+pitch-width,q+pitch])if(t<length-.2)list.push(t)
    }
    return [...list,length]
  }
  const along=cuts(z-a),across=cuts(depth)
  const point=(d:number,q:number)=>b.coord(d,u+s*q,street(b,d,u+s*q)+.1)
  for(let i=1;i<along.length;i++)for(let j=1;j<across.length;j++){
    const d=a+along[i-1],e=a+along[i],p=across[j-1],q=across[j]
    const m=b.coord((d+e)/2,u+s*(p+q)/2,0)
    if(land.railPierClear&&!land.railPierClear(m.x,m.z,1.6))continue
    const band=e-d<=width+.01||q-p<=width+.01
    b.quad('paving-open',point(d,p),point(e,p),point(e,q),point(d,q),band?joint:color,1.2)
  }
}

/** Face with raised letters. h is the height of the Korean letters. */
export function letters(b:Batch,key:string|undefined,d:number,x:number,y:number,h:number,s:number){
  if(key)b.face(key,d,x,y,h*8.6,h*1.72,s*HALF)
}

/** Name pylon beside the approach, with a blue panel on each broad side. */
export function pylon(b:Batch,key:string|undefined,d:number,x:number,h=8.2){
  const y=street(b,d,x),w=h*.2
  b.box('paint',d,x,y+h/2-.1,w,h+.2,.42,0x4f555a)
  if(key)for(const o of [-1,1])b.face(key,d+o*.225,x,y+h*.6,w*.9,h*.76,o>0?PI:0)
}

/** Board above an entrance: route badge, station name and way in. */
export function gateBoard(b:Batch,key:string|undefined,d:number,x:number,y:number,w:number,s:number){
  const h=w/8
  b.box('paint',d,x,y,.14,h+.12,w+.12,0x1d57a8)
  if(key)b.face(key,d,x+s*.078,y,w,h,s*HALF)
}

/** Covered walk from the entrance towards the street. */
export function coveredWalk(b:Batch,d:number,u:number,v:number,color:number,width=2.6){
  const n=Math.max(1,Math.round(Math.abs(v-u)/3.2)),pitch=(v-u)/n
  for(let i=0;i<=n;i++){
    const x=u+pitch*i,y=street(b,d,x)
    for(const o of [-1,1])b.box('paint',d+o*width/2,x,y+1.35,.1,2.7,.1,color)
    if(i===n)continue
    const h=street(b,d,x+pitch),top=(y+h)/2+2.76
    b.box('paint',d,x+pitch/2,top,Math.abs(pitch)+.04,.1,width+.7,color)
  }
}

/** Flag poles on a low plinth. */
export function flags(b:Batch,d:number,x:number,count=3){
  const y=street(b,d,x)
  b.box('base',d,x,y+.2,1.1,.6,count*1.7,0xc2c0b9)
  for(let i=0;i<count;i++)b.pole('steel',d+(i-(count-1)/2)*1.5,x,y+4.9,.05,9,0xd4d7d8)
}
