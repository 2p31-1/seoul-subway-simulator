import {Color,Matrix4,Vector3} from 'three'
import type {Batch} from './geometry.ts'
import {crowns} from './seoul-facades.ts'

// A Korean pine by the railway: a bare trunk, then crowns that grow narrower
// upwards with gaps between them, and a thin leader above the last one.
// Cab view NRUz2h4sTOs 00:06 to 00:29. The proportions are estimates.
const tones=[0x7d9a86,0x6f8f78,0x8aa08a,0x64826e]
const tiers=[[.1,.5,.62],[.36,.42,.47],[.62,.36,.3]]
const matrix=new Matrix4(),size=new Vector3()
export function pine(b:Batch,x:number,y:number,z:number,height:number,rng:()=>number){
  const tone=new Color(tones[Math.floor(rng()*tones.length)]).multiplyScalar(.5+rng()*.3)
  const lean=(rng()-.5)*height*.06
  for(const [foot,tall,wide] of tiers){
    const reach=height*wide*(.8+rng()*.45)
    matrix.makeRotationY(rng()*Math.PI)
    matrix.scale(size.set(reach,height*tall,reach*.95))
    matrix.setPosition(x+lean*foot+(rng()-.5)*height*.05,y+height*foot,z+(rng()-.5)*height*.05)
    b.add(crowns[rng()<.6?0:2],'Seoul foliage',matrix,tone)
  }
  if(b.kit.has('Seoul bark'))b.rod('Seoul bark',new Vector3(x,y-.5,z),new Vector3(x+lean*.7,y+height*.74,z),height*.011,0x4d4238)
}
