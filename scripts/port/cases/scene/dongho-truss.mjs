import {donghoPiers,donghoTruss} from '../../../../src/scene/dongho-truss.ts'
const beams=coarse=>()=>{const out=[];donghoTruss((...a)=>out.push(a),coarse);return {input:coarse,output:out}}
export default {piers:()=>({input:null,output:donghoPiers}),near:beams(false),far:beams(true)}
