import test from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {gapAt} from '../src/scene/way.ts'
import {unyeonWoods} from '../src/scene/unyeon-woods.ts'

const all=()=>{
  const trees=[]
  for(let i=-82;i<-74;i++)for(let j=50;j<57;j++)unyeonWoods(i,j,(x,z,h,w)=>trees.push([x,z,h,w]))
  return trees
}

test('the woods beside Incheon Line 2 stand in one place and clear of both tracks',()=>{
  const trees=all()
  assert.deepEqual(trees,all());assert.ok(trees.length>120&&trees.length<320,trees.length+' trees')
  const {plan,tracks}=departure(db,'Kb',0,1),c=new Course(plan.line,1,tracks)
  const from=c.stations.find(s=>s.stop.code==='I226').d,to=c.stations.find(s=>s.stop.code==='I227').d
  const rails=[]
  for(let d=from;d<to+50;d+=2)for(const x of [0,gapAt(c,d)]){const p=c.frame(d);rails.push([p.x-p.dz*x*c.layoutSign(d),p.z+p.dx*x*c.layoutSign(d)])}
  for(const [x,z] of trees){
    const near=Math.min(...rails.map(([u,v])=>Math.hypot(u-x,v-z)))
    assert.ok(near>3.4&&near<45,`${x.toFixed()} ${z.toFixed()} ${near}`)
  }
})
