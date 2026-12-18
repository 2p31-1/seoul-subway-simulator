// 모든 계통·방향에서 고르게 고른 구간의 선로변 시설과 신호등 색.
import {Batch} from '../../../../src/scene/geometry.ts'
import {postPosition,updateWayside,wayside} from '../../../../src/scene/wayside.ts'
import {routes} from '../../../../src/seoul/network.ts'
import {Simulation} from '../../../../src/simulation.ts'
import {surfaces,trip} from '../../fixture.mjs'
let kit
const run=(route,dir)=>async()=>{
  kit??=await surfaces()
  const {plan,course:c,input}=await trip(route,dir>0?0:-1,dir),sim=new Simulation(c,plan,'drive')
  sim.phase='driving'
  const chunks=[],output=[],posts=[]
  const count=Math.min(16,Math.ceil((c.length+360)/300)),stride=(c.length+60)/count
  for(let i=0;i<count;i++){
    const a=-180+stride*i,z=a+300,b=new Batch(c,kit)
    wayside(b,a,z);b.finish()
    const lens=b.group.children.find(m=>m.geometry.type==='CircleGeometry'),positions=[0,1,2,3].map(k=>a+300*(k*.4-.5)),colours=[]
    if(lens)for(const at of positions){
      sim.position=at;updateWayside(b,sim)
      colours.push(lens.instanceColor.array.slice())
    }
    chunks.push({a,z,positions});output.push({group:b.group,colours})
    if(!colours.length)continue
    // 위에서 사본을 남겼으니 견줄 모형은 처음 색으로 되돌린다.
    const fresh=new Batch(c,kit);wayside(fresh,a,z);output.at(-1).group=fresh.finish().group
  }
  for(let d=0;d<c.length;d+=c.length/150)for(const reverse of [false,true])for(const adjacent of [false,true])posts.push(postPosition(c,d,reverse,.231,2.74,adjacent)??null)
  return {input:{...input,last:sim.final.index,chunks},output:{chunks:output,posts}}
}
export default Object.fromEntries(Object.keys(routes).flatMap(r=>[1,-1].map(d=>[r+(d>0?'+':'-'),run(r,d)])))
