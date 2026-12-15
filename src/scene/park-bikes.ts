import {Vector3 as V,Matrix4,TorusGeometry} from 'three'
import type {Batch} from './geometry.ts'

const tire=new TorusGeometry(.33,.026,4,14)
const rim=new TorusGeometry(.3,.017,3,14)
// Nine Seoul Bike docks. p is the centre at grade; the front basket
// faces the local +x direction, and the row follows the local z axis.
export function bikeRack(b:Batch,p:V,yaw:number){
  const u=Math.sin(yaw),v=Math.cos(yaw)
  const at=(w:number,h:number,l:number)=>new V(p.x+v*w+u*l,p.y+h,p.z-u*w+v*l)
  const box=(w:number,h:number,l:number,width:number,height:number,length:number,color:number)=>{
    const q=at(w,h,l)
    b.block('base',q.x,q.y,q.z,width,height,length,color,yaw)
  }
  for(let i=-4;i<=4;i++){
    const q=i*.88
    box(.63,.34,q,.18,.7,.18,0x227960)
    if(i===-3||i===2)continue
    for(const s of [-1,1]){
      const wheel=new Matrix4().makeRotationY(yaw).setPosition(at(.52*s,.34,q))
      b.add(tire,'base',wheel,0x24282c)
      b.add(rim,'base',wheel,0x6dc743)
      for(let j=0;j<4;j++){
        const dx=.30*Math.cos(j*Math.PI*.25),dy=.30*Math.sin(j*Math.PI*.25)
        b.rod('base',at(.52*s+dx,.34+dy,q),at(.52*s-dx,.34-dy,q),.005,0x8c9491)
      }
      b.rod('base',at(.52*s,.34,q),at(.38*s,.82,q),.026,0xe4e2d1)
      b.rod('base',at(.38*s,.82,q),at(0,.31,q),.027,0xe4e2d1)
    }
    b.rod('base',at(-.52,.34,q),at(0,.31,q),.034,0x80ba51)
    box(-.32,.71,q,.21,.12,.11,0x76b641)
    box(-.4,.83,q,.25,.077,.14,0x354444)
    box(.4,.88,q,.052,.06,.59,0x3c544f)
    box(.48,.69,q,.29,.17,.33,0x425d58)
  }
}
