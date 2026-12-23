import test from 'node:test'
import assert from 'node:assert/strict'
import {postStrip,strip} from '../src/scene/stations/express-plaques.ts'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {signs} from '../src/scene/signs.ts'
import {wrapAngle} from '../src/scene/geometry.ts'

test('곤지암과 여주의 기둥에만 파란 세로 역명판이 있고 글자가 한 줄로 내려간다',()=>{
  for(const [code,name,en] of [['K415','곤지암','Gonjiam'],['K420','여주','Yeoju']]){
    const panel=postStrip({code,name,en}),drawn=[]
    assert.ok(Math.abs(panel.width-strip.r*wrapAngle)<1e-9)
    assert.ok(Math.abs(panel.px/panel.py-panel.width/panel.height)<.01,'그림 비율')
    panel.paint({fillRect(){},fillText:(t,x,y)=>drawn.push([t,x,y])})
    assert.deepEqual(drawn.map(v=>v[0]),[...name,en])
    for(let i=1;i<drawn.length;i++)assert.ok(drawn[i][2]-drawn[i-1][2]>80&&drawn[i][2]<panel.py-20)
  }
  assert.equal(postStrip({code:'K418',name:'부발',en:'Bubal'}),undefined)
})

test('행선판은 두 방향 모두 가까운 역을 화살표 쪽에 적고 옆에 노선 원을 둔다',t=>{
  const seen=new Map(),old={Path2D:globalThis.Path2D,document:globalThis.document}
  Object.assign(globalThis,{Path2D:class{},document:{documentElement:{lang:'ko'},createElement(){
    const words=[]
    return {getContext:()=>new Proxy({words,createLinearGradient:()=>({addColorStop(){}}),
      fillText:(value,x)=>words.push([value,x])},{get:(o,k)=>o[k]??(()=>{})})}
  }}})
  t.after(()=>Object.assign(globalThis,old))
  for(const dir of [-1,1]){
    const {plan,tracks}=departure(db,'Kh',dir>0?0:db.Kh.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    for(const st of c.stations.filter(s=>s.outside)){
      const materials=new Map(),jobs=[],kit={sign:(k,map)=>materials.set(k,{map}),material:k=>materials.get(k),remove(){}}
      const labels=signs(kit,c,st,seoulNetwork(db),jobs)
      jobs.forEach(draw=>draw())
      labels.wayfinding.forEach((key,i)=>{
        const words=materials.get(key).map.image.getContext('2d').words,names=words[2][0].split('  ')
        const line=words.find(w=>w[0]==='경강선')
        assert.ok((i%2?1:-1)*(line[1]-512)>200,st.stop.code)
        const at=c.line.stops.findIndex(s=>s.code===st.stop.code)
        const far=names.map(n=>Math.abs(c.line.stops.findIndex(s=>s.name===n)-at))
        assert.ok(far.every(n=>n>0),st.stop.code+names)
        assert.deepEqual(far,[...far].sort((a,b)=>i%2?b-a:a-b),st.stop.code+names)
        seen.set(st.stop.code+i%2,names.join())
      })
    }
  }
  assert.equal(seen.size,2*8)
})
