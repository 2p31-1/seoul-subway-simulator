import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Batch} from '../src/scene/geometry.ts'
import {openStation} from '../src/scene/openStation.ts'
import {suinHall,suinSlab} from '../src/scene/stations/suin-hall.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

const labels={nameFor:()=>'name',ads:['ad','ad','ad','ad'],exit:'exit',led:'led',platform:'platform',pole:'pole',exterior:'exterior'}
for(const dir of [1,-1])test(`Suin buildings leave the platforms and tracks open, direction ${dir}`,()=>{
  const {plan,tracks}=departure(db,'Kd',dir===1?0:db.Kd.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),seen=[]
  for(const st of c.stations.filter(s=>suinHall(c,s))){
    seen.push(st.stop.code)
    const e=st.edge,far=gapAt(c,st.d),siding=sidingAt(c,st.d),gap=st.siding==='outer'?siding:far
    const aprons=st.siding==='inner'?[{left:siding+e,right:-e,fence:0},{left:far+e,right:far-siding-e,fence:0}]:st.layout==='island'?[{left:e,right:gap-e,fence:0},{left:far-gap+e,right:far-e,fence:0}]
      :[{left:-e-st.width,right:-e,fence:-1},{left:gap+e,right:gap+e+st.width,fence:1}]
    const b=new Batch(c,{material:()=>({}),has:()=>false,set(){}}),calls={box:[],pole:[],sweep:[],rod:[],face:[],quad:[]}
    for(const [method,list] of Object.entries(calls))b[method]=(...args)=>list.push(args)
    openStation(b,st,aprons,labels,c.line.train.floor-.026,gap,()=>{})
    const roads=[0,far,...(siding?[siding,far-siding]:[])],half=c.line.train.width/2+.05
    for(const axis of roads){
      for(const [key,d,x,y,w,h] of calls.box)if(y+h/2>.3&&y-h/2<4.35)
        assert.ok(Math.abs(x-axis)-w/2>half,`${st.stop.name} ${key} box ${x},${y} w ${w} at ${d-st.d} road ${axis}`)
      for(const [key,d,x,y,r,h] of calls.pole)if(y+h/2>.3&&y-h/2<4.35)
        assert.ok(Math.abs(x-axis)-r>half,`${st.stop.name} ${key} pole ${x},${y} ${d-st.d}`)
      // Nothing crosses the contact wire below the slab of a hall.
      for(const [key,d,x,y,w,h] of calls.box)if(suinSlab(c,st,d)&&x-w/2<axis&&x+w/2>axis&&w>4&&y+h/2>.3&&y-h/2<8)
        assert.ok(y-h/2>6.2,`${st.stop.name} ${key} beam at ${y}`)
    }
    // A building never stands in the walking space of a platform.
    for(const {left,right} of aprons)for(const [key,d,x,y,w,h,l] of calls.box)
      if(l>10&&w>2&&y+h/2>1.3&&y-h/2<3.2&&Math.abs(d-st.d)<50)
        assert.ok(x+w/2<left+.2||x-w/2>right-.2,`${st.stop.name} ${key} wall ${x} w ${w}`)
  }
  assert.deepEqual(seen.sort(),['K249','K250','K259','K264','K266','K267'])
})
