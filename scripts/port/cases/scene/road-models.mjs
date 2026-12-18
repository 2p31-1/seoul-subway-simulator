// 차체 여덟 종의 가까운 모형과 먼 모형, 노선 번호가 붙은 버스.
import {roadBody,fleetMaterial} from '../../../../src/scene/road-models.ts'
import {busTerminals} from '../../../../src/scene/bus-routes.ts'
import {surfaces} from '../../fixture.mjs'
const kinds=['sedan','suv','taxi','blue','green','kia','truck','van'],cases={}
for(const kind of kinds)for(const far of [false,true])cases[kind+(far?' far':'')]=()=>({input:{kind,far,route:null},output:roadBody(kind,far)})
const named=Object.keys(busTerminals).filter(n=>/^\d{3,4}$/.test(n))
for(const route of [named[0],named[5],named.at(-1),'999','서울12','N15'])
  cases['blue '+route]=()=>({input:{kind:'blue',far:false,route},output:roadBody('blue',false,route)})
cases.material=async()=>({input:null,output:fleetMaterial(await surfaces())})
export default cases
