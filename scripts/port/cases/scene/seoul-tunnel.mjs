import {Batch} from '../../../../src/scene/geometry.ts'
import {borePortal,boreSpacing,cityVaults,earlyBores,lineNineArch,lineNineShield,lineNineVaults,lineNineWall,saetgangCuts,saetgangPortal,seoulTunnel} from '../../../../src/scene/seoul-tunnel.ts'
import {trip,surfaces} from '../../fixture.mjs'
// 역 앞뒤의 칸. 903·913·914는 이른 분기, 916은 샛강 환기구, P144-1은 광명 셔틀이다.
const routes=[['K9',0,1,['903','909','913','914','915','916','917','920','925','926','929','931']],['K9',-1,-1,['903','909','913','914','916','931']],
  ['K1G',0,1,['P144-1']],['K1G',-1,-1,['P144-1']],['K2',0,1,['201','222']],['K4',-1,-1,['420','417','418']],['K4',0,1,['417','418']],['K3',0,1,['348']],['K3',-1,-1,['348']],['K5',0,1,['521','532']]]
export default Object.fromEntries(routes.map(([route,from,dir,codes])=>[route+(dir>0?'+':'-'),async()=>{
  const {course:c,input}=await trip(route,from,dir),kit=await surfaces(),at=[],chunks=[],pure=[]
  for(const code of codes){
    const st=c.stations.find(s=>s.stop.code===code)
    if(!st)throw Error('역 없음 '+route+' '+code)
    for(let k=-1170;k<1170;k+=130)if(c.tunnel(st.d+k)&&c.tunnel(st.d+k+48))for(const tube of [false,true]){
      const a=st.d+k,b=new Batch(c,kit);seoulTunnel(b,a,a+48.5,tube);at.push([a,+tube]);chunks.push(b.finish().group)
    }
  }
  for(let d=0;d<c.length;d+=c.length/700)pure.push(lineNineShield(c,d),lineNineArch(c,d),lineNineWall(c,d),boreSpacing(c,d,3.9))
  const portals=new Batch(c,kit);borePortal(portals,at[0][0]);saetgangPortal(portals,at[1][0]+9)
  return {input:{...input,at},output:{chunks,pure,bores:earlyBores(c).map(b=>[b.a,b.z,b.from,b.to,b.partition]),cuts:saetgangCuts(c),nine:lineNineVaults(c).map(v=>[v.a,v.z,v.wall]),vaults:cityVaults(c).flat(),portals:portals.finish().group}}
}]))
