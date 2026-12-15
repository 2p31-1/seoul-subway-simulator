import type {TrainSpec} from '../fleet.ts'
import type {CoachMesh} from '../geometry.ts'
import type {CarSpace} from '../shell.ts'
import * as K2 from './K2.ts'
import * as K3 from './K3.ts'
import * as K4 from './K4.ts'
import * as K6 from './K6.ts'
import * as K7 from './K7.ts'
import * as K8 from './K8.ts'
import * as K9 from './K9.ts'
import * as Ka from './Ka.ts'
import * as Kb from './Kb.ts'
import * as Kc from './Kc.ts'
import * as Kd from './Kd.ts'
import * as KeX from './KeX.ts'
import * as Kf from './Kf.ts'
import * as Kg from './Kg.ts'
import * as Kh from './Kh.ts'
import * as Ki from './Ki.ts'
import * as Kl from './Kl.ts'
import * as Km from './Km.ts'
import * as Ko from './Ko.ts'
import * as Kp from './Kp.ts'

type Model={
  face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean):void
  stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number,cab:boolean):void
}
const models:Readonly<Record<string,Model>>={K2,K3,K4,K6,K7,K8,K9,Ka,Kb,Kc,Kd,KeX,Kf,Kg,Kh,Ki,Kl,Km,Ko,Kp}
export const hasPhotoModel=(code:string)=>Object.hasOwn(models,code)

export function photoFace(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  const model=models[f.code]
  if(!model)return false
  model.face(m,f,g,rear)
  return true
}

export function photoStripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number,cab=false){
  const model=models[f.code]
  if(!model)return false
  model.stripe(m,f,x,z0,z1,cab)
  return true
}
