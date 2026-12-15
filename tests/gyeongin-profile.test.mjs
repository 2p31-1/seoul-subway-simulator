import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import test from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {guroLocal} from '../src/seoul/guro-profile.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
const near=(a,b)=>assert.ok(Math.abs(a-b)<.001,`${a} vs ${b}`)

for(const kind of ['free','급행','구로 착발']){
  test('Gyeongin '+kind+' preserves both Guil levels and checks each directional ramp',()=>{
    const common=new Map()
    for(const dir of [1,-1]){
      const run=runs.find(r=>r[2]==='K1'&&r[3]===dir&&(kind==='구로 착발'?guroLocal({run:r}):r[1]===kind))
      if(kind!=='free')assert.ok(run)
      const booking=run?{run,runs,day:0,at:0}:undefined
      const {plan,tracks}=departure(db,'K1',run?.[4][0][0]??(dir===1?0:64),dir,booking)
      const c=new Course(plan.line,dir,tracks)
      const station=name=>c.stations.find(s=>s.stop.name===name)
      const guil=station('구일').d,gaebong=station('개봉').d,incheon=station('인천').d
      const deck=kind==='free'&&dir===1?26.3:17.5
      near(c.frame(guil).y,deck)
      near(c.frame(guil+dir*490).y,deck)
      near(c.frame(gaebong).y,17.8)
      near(c.frame(station('백운').d).y,34.2)
      near(c.frame(incheon).y,9.2)
      for(const s of c.stations.filter(s=>dir*(s.d-gaebong)>=0)){
        const rail=c.frame(s.d).y
        assert.equal(s.elevationSource,'model')
        assert.equal(s.railZ,undefined)
        near(s.ground-s.platformDepth,rail)
        for(const end of [-1,1])near(c.frame(s.d+end*c.halfTrain).y,rail)
        if(dir===1)common.set(s.stop.code,rail)
        else near(rail,common.get(s.stop.code))
      }
      assert.equal(common.size,19)
      const points=c.track.profile.filter(([d])=>dir*(d-guil)>=0)
      for(let i=1;i<points.length;i++){
        const [a,y,r]=points[i-1],[b,z,s]=points[i],length=b-a-r-s
        assert.ok(length>0&&Math.abs(z-y)<.03*(length-Math.min(70,.145*length)))
      }
      // Also exercise the actual Float32 tangent and terrain interpolation.
      let peak=0,maxGap=0
      for(let d=guil;dir*(incheon-d)>=0;d+=dir*.5){
        peak=Math.max(peak,Math.abs(c.grade(d)))
        if(dir*(d-gaebong)>=0)maxGap=Math.max(maxGap,c.frame(d).y-c.surfaceLevel(d))
      }
      assert.ok(peak<=.03,'grade '+peak)
      assert.ok(maxGap<5,'rail above interpolated ground '+maxGap)
    }
  })
}
