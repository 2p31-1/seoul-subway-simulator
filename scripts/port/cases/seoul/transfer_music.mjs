// seoul/transfer-music.ts: 환승곡 두 편을 배속마다 합성한 표본.
import {transferMusic,transferLead,transferPiece} from '../../../../src/seoul/transfer-music.ts'

function render(piece,rate){
  let buffer
  const node={connect(){},disconnect(){},start(){},gain:{},set buffer(b){buffer=b}}
  transferMusic({state:'running',currentTime:0,createBufferSource:()=>node,createGain:()=>node,
    createBuffer(channels,length,hz){
      if(channels!==2||hz!==24000)throw Error('Unexpected transfer music format')
      const data=[new Float32Array(length),new Float32Array(length)]
      return {getChannelData:i=>data[i]}
    }},piece,1,rate)
  return {left:buffer.getChannelData(0),right:buffer.getChannelData(1)}
}
const rates=[.5,1,1.2,2,3,4,8]
export default {
  lead:()=>({input:rates,output:Float64Array.from(rates,transferLead)}),
  ...Object.fromEntries([false,true].flatMap(korail=>[1,1.2,2,4].map(rate=>[(korail?'korail ':'metro ')+rate,
    ()=>({input:{korail,rate},output:render(korail,rate)})]))),
  ...Object.fromEntries(['vivaldi','mozart'].flatMap(piece=>[1,2,4].map(rate=>[piece+' '+rate,
    ()=>({input:{piece,rate},output:render(piece,rate)})]))),
  piece:()=>{
    const lines=['K1','K1G','K2','K4','K5','K5M','K6','K7','K8','K9','Ka','Kb','Kc','Kd']
    const input=lines.flatMap(line=>[false,true].flatMap(korail=>['original','classic'].map(tune=>({tune,korail,line}))))
    return {input,output:input.map(({tune,korail,line})=>transferPiece(tune,korail,line))}
  }
}
