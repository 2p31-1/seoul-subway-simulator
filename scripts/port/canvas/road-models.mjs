import {fleetMaterial} from '../../../src/scene/road-models.ts'
const kit={has:()=>false,keep:t=>t,set(){}}
export default ({capture})=>{capture('atlas',()=>fleetMaterial(kit))}
