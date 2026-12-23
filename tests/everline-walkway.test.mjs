import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {guidewayDeck} from '../src/scene/guideway.ts'
import {gapAt} from '../src/scene/way.ts'

// The walkway is 0.5 m high and reaches the sides of the coaches.
for(const dir of [1,-1])test(`the EverLine walkway stays clear of the coaches on both tracks, direction ${dir}`,()=>{
  const {plan,tracks}=departure(db,'Kk',dir>0?0:db.Kk.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
  const l=c.lengthOfCar,pivot=l*.348,sweep=Math.max(pivot**2,(l/2)**2-pivot**2)/2
  let least=9,narrow=9,wide=0
  const b=new Proxy({course:c},{get:(o,k)=>k in o?o[k]:(...p)=>{
    if(k!=='sweep')return {}
    const [,a,z,points,,,,mid,,,stretch]=p
    if(Math.max(...points.map(q=>q[1]))<.42)return
    for(let d=a;d<=z;d+=1){
      const half=Math.max(...points.map(q=>Math.abs(q[0])))*(stretch?stretch(d):1),x=mid(d)
      const need=c.line.train.width/2+.02+sweep*Math.abs(c.curvature(d))
      least=Math.min(least,x-half-need,gapAt(c,d)-x-half-need)
      if(points.length===4){narrow=Math.min(narrow,half*2);wide=Math.max(wide,half*2)}
    }
  }})
  for(let a=0;a<c.length;a+=60)guidewayDeck(b,a,Math.min(c.length,a+60),()=>0,false)
  assert.ok(least>=0,`clearance ${least.toFixed(3)}`)
  assert.ok(narrow>.22&&wide<=.72,`${narrow} ${wide}`)

})
