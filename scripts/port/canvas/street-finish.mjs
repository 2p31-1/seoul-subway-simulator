import * as T from 'three'
import {streetMaterials,StreetSigns} from '../../../src/scene/street-finish.ts'
// 표지 시트는 재질표마다 하나라 이름마다 새 재질표를 쓴다.
const kit=()=>({has:()=>false,keep:t=>t,set(){}})
export default ({capture})=>{
  capture('streets',()=>streetMaterials(kit()))
  for(const key of ['bus','limit|60','limit|100','street|을지로|Eulji-ro|'])
    capture(key,()=>new StreetSigns(kit()).surface({add(){}},key,new T.Matrix4()))
}
