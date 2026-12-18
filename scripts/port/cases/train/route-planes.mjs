import {Group} from 'three'
import {getTrainSpec} from '../../../../src/train/fleet.ts'
import {cabPosition} from '../../../../src/train/cab.ts'
import {RouteMonitor} from '../../../../src/train/metro-desk.ts'
const cases={}
for(const code of ['K2','K2D','K3','K4','K5','K6','K7','K8'])cases[code]=()=>{
  const f=getTrainSpec(code),parent=new Group()
  new RouteMonitor(parent,cabPosition(f).x,f.floor,-f.length/2,f.code==='K6',f.code==='K2')
  return {input:{code},output:parent.children.map(m=>m.geometry)}
}
export default cases
