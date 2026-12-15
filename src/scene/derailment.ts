import {Vector3,type Object3D} from 'three'
import type {Derailment} from '../simulation.ts'

// Approximate coupler centre above the rail. The rail pose is restored by
// locate() every frame, so pausing or resampling never accumulates rotation.
const pivot=.82
const unit=(x:number)=>Math.min(1,Math.max(0,x))

/** Apply a rigid coach displacement in its own track frame (forward is -Z).
 * The simulation already supplies the sliding distance. Use the same clearance
 * setting for the entire consist, including trains straddling a portal. */
export function derailCar(car:Object3D,i:number,length:number,incident:Derailment,tunnel:boolean,ahead?:Object3D){
  const {elapsed,duration,side,speed,limit,cause}=incident
  if(elapsed<=0||duration<=0)return
  const t=unit(elapsed/duration),curve=cause==='overspeed'
  const force=curve?unit((speed-limit)/50+speed/240):unit(speed/85)
  const offset=side*(tunnel?.055+.035*force:curve?1.42+1.45*force:.48+1.15*force)
  const lean=-side*(tunnel?.024+.027*force:.075+.105*force)
  const drop=.13+.13*force

  // The front joint of the affected coach moves first. The same travelling
  // disturbance is sampled at each shared joint, with faster impact onset
  // and a small rebound as the wheels drop off the rail.
  function joint(j:number){
    const distance=j-incident.car
    const links=distance<0?-1.35*distance:distance
    const strength=Math.exp(-links*(curve?.27:.38))
    const delay=Math.min(.68,links*(curve?.065:.042))
    const u=unit((t-delay)/Math.min(curve?.54:.33,1-delay))
    const progress=u*u*(3-2*u)
    const bounce=Math.sin(progress*Math.PI*2)*(1-progress)
    const shift=progress-.13*bounce
    return {x:offset*strength*shift,y:-drop*strength*(progress+.48*bounce),progress,
      roll:lean*strength*(progress-.34*bounce)}
  }

  // Project each fixed-length link onto the rail, anchored at the nose.
  // Following coaches take up the lost longitudinal distance as the train
  // bends. Do not add forward travel through a buffer or another train.
  let front=joint(0),z=0
  for(let j=0;j<=i;j++){
    const back=joint(j+1)
    const dx=front.x-back.x,dy=front.y-back.y
    const span=Math.sqrt(length*length-dx*dx-dy*dy)
    const shortening=length-span
    if(j===i){
      car.translateX((front.x+back.x)/2)
      car.translateY(pivot+(front.y+back.y)/2)
      car.translateZ(z-shortening/2)
      car.rotateY(Math.atan2(-dx,span))
      car.rotateX(Math.asin(dy/length))
      car.rotateZ((front.roll+back.roll)/2)
      car.translateY(-pivot)
      // Adjacent rail tangents differ on a bend. Ease the leading coupler
      // onto the preceding coach as the disturbance reaches this joint.
      if(ahead&&!tunnel&&front.progress>0){
        const target=new Vector3(0,pivot,length/2).applyQuaternion(ahead.quaternion).add(ahead.position)
        const nose=new Vector3(0,pivot,-length/2).applyQuaternion(car.quaternion).add(car.position)
        car.position.addScaledVector(target.sub(nose),front.progress)
      }
    }
    z-=shortening
    front=back
  }
}
