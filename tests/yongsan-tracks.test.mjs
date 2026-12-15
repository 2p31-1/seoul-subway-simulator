import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {yongsanTracks,yongsanTrainPath} from '../src/scene/yongsan-tracks.ts'

function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const distance=(p,q)=>Math.hypot(p.x-q.x,p.z-q.z)

for(const dir of [1,-1]){
  test('the playable tracks and their scenery use the same rail coordinates '+dir,()=>{
    for(const [key,id] of [['K1',dir>0?'oneDown':'oneUp'],['Kc',dir>0?'down':'up']]){
      const c=course(key,dir),hub=yongsanTracks(c),road=hub[id]
      assert.ok(hub.from<hub.yongsan&&hub.yongsan<hub.to)
      for(const p of road.points){
        const d=hub.yongsan+dir*p.s,q=c.frame(d)
        assert.ok(distance(p,q)<.01,key+' '+p.s)
        assert.ok(Math.abs(p.y-q.y)<.005,key+' '+p.s)
        assert.ok(Math.abs(c.grade(d))<=.03)
        assert.ok(p.dx*q.dx*dir+p.dz*q.dz*dir>.999)
      }
      if(key==='Kc'){
        assert.equal(c.tunnel(hub.yongsan+dir*(road.start-10)),true)
        assert.equal(c.tunnel(hub.yongsan+dir*(road.start+10)),false)
        for(const p of hub.down.points.filter(p=>p.s>=-845&&p.s<=-782)){
          const q=hub.up.point(p.s+5)
          const gap=(q.z-p.z)*p.dx-(q.x-p.x)*p.dz
          assert.ok(gap>3.86&&gap<4.4)
        }
      }
    }
  })
}

const hub=yongsanTracks(course('K1',1))
test('the four overhead roads cross both Line 1 tracks on their own spans',()=>{
  // OSM ways 308993311, 308993307, 380059536 and 380059578, respectively.
  for(const [id,x,z,u,v] of [
    ['down',-786.8,3462.6,-791.4,3679.2],['up',-790.9,3464.3,-795.5,3678],
    ['ktx',-747.7,3548.3,-769,3655.2],['spur',-753.4,3554.2,-774.3,3659.3]
  ]){
    const road=hub[id]
    assert.ok(distance(road.point(road.bridgeStart),{x,z})<.7)
    assert.ok(distance(road.point(road.bridgeEnd),{x:u,z:v})<.7)
    for(const lower of [hub.oneDown,hub.oneUp]){
      let matches=0
      for(const p of road.points)for(const q of lower.points){
        if((p.x-q.x)**2+(p.z-q.z)**2>4)continue
        assert.ok(p.s>road.bridgeStart&&p.s<road.bridgeEnd)
        assert.ok(p.y-q.y>9.5&&p.y-q.y<10.5)
        matches++
      }
      assert.ok(matches>0)
    }
  }
})

test('the connector has one continuous path and a separate shunting track',()=>{
  const {ktx,spur}=hub
  assert.ok(distance(ktx.point(spur.start),spur.point(spur.start))<.3)
  assert.ok(distance(ktx.point(-600),spur.point(-600))>3.5)
  for(const road of [ktx,spur,hub.down,hub.up,hub.oneDown,hub.oneUp]){
    let previous
    for(const p of road.points){
      assert.ok(Object.values(road.point(p.s)).every(Number.isFinite))
      assert.ok(Math.abs(Math.tan(p.pitch))<.03)
      if(previous){
        const ds=p.s-previous.s
        assert.ok(ds>0&&ds<=2.001)
        assert.ok(Math.abs(distance(p,previous)-ds)<.04)
      }
      previous=p
    }
    assert.equal(road.point(road.start-5).s,road.start)
    assert.equal(road.point(road.end+5).s,road.end)
  }
  for(const key of ['K1','K1D','K1S','Kc'])for(const dir of [1,-1]){
    const c=course(key,dir),path=yongsanTrainPath(c)
    assert.equal(path.point,ktx.point)
    assert.ok(path.start<path.bridgeStart-150&&path.end>path.bridgeEnd+150)
    assert.ok(path.from<path.yongsan&&path.to>path.yongsan)
  }
  for(const key of ['K1G','KcS','K2'])assert.equal(yongsanTracks(course(key,1)),undefined)
})
