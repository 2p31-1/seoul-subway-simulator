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
  const phase=Math.abs(Math.round(p.x+p.z))%3
  for(let i=-4;i<=4;i++){
    const q=i*.88
    const empty=i===phase-3||i===phase+2
    // Keep the post beside the wheel, with a latch reaching the fork.
    box(.52,.32,q+.19,.14,.64,.14,0x227960)
    box(.52,.62,q+.11,.16,.08,.32,empty?0xa4db52:0xd7dfd4)
    if(empty)continue
    const fit=(i+4+phase)%3
    const green=[0x76b641,0x92c83e,0x59b665][fit]
    for(const s of [-1,1]){
      const wheel=new Matrix4().makeRotationY(yaw).setPosition(at(.52*s,.34,q))
      b.add(tire,'base',wheel,0x24282c)
      b.add(rim,'base',wheel,green)
      for(let j=0;j<3;j++){
        const angle=j*Math.PI/3+i*.4
        const dx=.30*Math.cos(angle),dy=.30*Math.sin(angle)
        b.rod('base',at(.52*s+dx,.34+dy,q),at(.52*s-dx,.34-dy,q),.005,0x8c9491)
      }
      b.rod('base',at(.52*s,.34,q),at(.38*s,.82,q),.026,0xe4e2d1)
      b.rod('base',at(.38*s,.82,q),at(0,.31,q),.027,0xe4e2d1)
    }
    b.rod('base',at(-.52,.34,q),at(0,.31,q),.034,green)
    box(-.52,.71,q,.44,.085,.11,green)
    box(-.75,.70,q,.026,.06,.085,0xd94837)
    const seat=.87+fit*.065
    box(-.38,(.8+seat)/2,q,.04,seat-.8,.04,0x909b99)
    box(-.4,seat,q,.25,.077,.14,0x354444)
    box(.38,.92,q,.045,.22,.045,0xbfc7c3)
    box(.38,1.02,q,.035,.035,.55,0xbfc7c3)
    for(const side of [-1,1])box(.35,1.02,q+side*.25,.115,.052,.12,0x32403e)
    // A dark inset suggests an open basket without modelling the mesh.
    box(.55,.855,q,.31,.19,.35,0x425d58)
    box(.55,.95,q,.266,.01,.306,0x1f302f)
  }
}
