import {texture} from '../../encode.mjs'
import {surfaces} from '../../fixture.mjs'
import {lightingMode} from '../../../../src/scene/materials.ts'
const keys=['base','rubber','paint','steel','chrome','glass','light','dim','gloom','red','lamp','strip','shadow','reflection','bumps','ribs','cement','liner','bed',
  'stone','granite','tile','porcelain','grime','sleeper','rail-web','column','seoul-pier','cast-panel','ad0','ad1','ad2','ad3']
export default {
  facades:async()=>({input:null,output:texture((await surfaces()).facades)}),
  table:async()=>{const kit=await surfaces();return {input:keys,output:keys.map(k=>[kit.material(k),kit.material(k,true)])}},
  light:()=>{const input=[];for(let t=1.7e12;t<1.7e12+400*864e5;t+=37e5*11)input.push(t);return {input,output:input.map(t=>lightingMode('real',t))}}
}
