import {Group,Matrix4} from 'three'
import {getTrainSpec} from '../../../../src/train/fleet.ts'
import {cabPosition} from '../../../../src/train/cab.ts'
import {SaloonMonitor} from '../../../../src/train/cctv.ts'
const cases={}
const times=[0,100,245,400,491,700,1400,2300,2545,2800]
for(const [code,vehicle] of [['K1','312025'],['K1','312014'],...['K2','K3','K4','K5','K6','K7','K8'].map(c=>[c])])for(const low of [false,true])
  cases[code+(vehicle??'')+(low?' low':'')]=()=>{
    const f=getTrainSpec(code,vehicle),lead=new Group()
    const monitor=new SaloonMonitor(lead,cabPosition(f),f.floor,f.length,f.code!=='K1')
    const {camera,display,target}=monitor
    // 그리는 순간의 카메라와 영역만 받아 적는 렌더러 대역이다.
    let shots=[]
    const renderer={shadowMap:{autoUpdate:true},getRenderTarget:()=>null,setRenderTarget(){},clear(){},render(_,c){
      c.updateMatrix()
      shots.push({camera:c.matrix.clone(),viewport:target.viewport.toArray()})
    }}
    const list=times.map(t=>{shots=[];monitor.update(renderer,null,t,low);return shots})
    display.updateMatrix()
    display.geometry.computeBoundingSphere()
    return {input:{code,vehicle:vehicle??null,low,times},output:{display:display.geometry,sphere:display.geometry.boundingSphere,
      place:new Matrix4().copy(display.matrix),size:[target.width,target.height],
      lens:[camera.fov,camera.aspect,camera.near,camera.far],shots:list}}
  }
export default cases
