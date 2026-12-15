import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {elevation} from '../src/course.ts'

const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
const close=(a,b)=>assert.ok(Math.abs(a-b)<.001,`${a} vs ${b}`)
function pair(key,type){
  const run=runs.find(r=>r[1]===type&&r[2]===key)
  assert.ok(run,key+' '+type)
  const {plan,tracks}=departure(db,key,run[4][0][0],run[3],{run,runs,day:0,at:0})
  return tracks[key].map((track,index)=>{
    const at=name=>track.stops.find(s=>plan.line.stops[s.i].name===name)
    const guro=at('구로'),guil=at('구일')
    const height=d=>elevation(track.profile,d)
    const along=u=>height(guro.d+(index?-u:u))
    close(along(0),21.9)
    for(const s of [guro,guil].filter(Boolean)){
      close(s.ground-s.platformDepth,height(s.d))
      for(const sign of [1,-1])close(height(s.d+sign*plan.line.train.count*plan.line.train.length/2),height(s.d))
    }
    // Check all ramps in travel order, including the return to Gaebong.
    const first=at('신도림').d,last=at(guil?'개봉':'가산디지털단지').d
    const points=track.profile.filter(([d])=>d>=Math.min(first,last)&&d<=Math.max(first,last))
    for(let i=1;i<points.length;i++){
      const [a,y,r]=points[i-1],[b,z,s]=points[i],run=b-a-r-s
      assert.ok(run>0&&Math.abs(z-y)<.03*(run-Math.min(70,.145*run)),key+' '+type+' '+a)
    }
    return {guro,guil,along,height}
  })
}

test('Guil puts only the westbound through local on the upper deck',()=>{
  for(const type of ['일반','경원 급행','급행','일반·급행선']){
    const inner=type==='급행'||type==='일반·급행선'
    const tracks=pair('K1',type)
    assert.deepEqual(tracks.map(t=>t.guro.platform),inner?['8','6']:['4','2'])
    assert.deepEqual(tracks.map(t=>t.guil.platform),inner?['3','2']:['4','1'])
    for(const [i,{guil,along,height}] of tracks.entries()){
      assert.equal(guil.side,inner?1:-1)
      assert.equal(guil.siding,inner?'bypass':'through')
      close(along(420),17.5)
      close(along(620),17.5)
      const level=!inner&&i===0?26.3:17.5
      close(along(1100),level)
      close(height(guil.d),level)
    }
  }
})

test('Gyeongbu flyovers clear both lower Gyeongin tracks and the Gwangmyeong roads rejoin',()=>{
  const [local,reverse]=pair('K1','일반')
  for(const [key,type] of [['K1S','일반'],['K1D','일반'],['K1S','급행'],['K1S','경원 급행']]){
    const tracks=pair(key,type)
    assert.deepEqual(tracks.map(t=>t.guro.platform),['3','1'])
    for(const track of tracks)for(const u of [385,420,470,500]){
      close(track.along(u)-local.along(u),8.8)
      close(track.along(u)-reverse.along(u),8.8)
    }
  }
  const shuttle=pair('K1G','일반'),main=pair('K1S','일반')
  assert.deepEqual(shuttle.map(t=>t.guro.platform),['9','5'])
  close(shuttle[1].along(350),26.3)
  close(shuttle[0].along(447),20.5)
  for(const u of [0,120,350]){
    close(shuttle[0].along(1353+u),main[0].along(1462+u))
    close(shuttle[1].along(1262+u),main[1].along(1350+u))
  }
  close(main[0].along(810)-shuttle[1].along(731),8.8)
  for(const track of pair('K1S','서울 급행')){
    close(shuttle[0].along(780)-track.along(805),8.8)
    assert.ok(main[0].along(970)-track.along(885)>8.8)
  }
})

test('the Yongsan short working keeps the same Guro faces across all route aliases',()=>{
  for(const key of ['K1','K1S','K1D']){
    const tracks=pair(key,'일반·급행선')
    assert.deepEqual(tracks.map(t=>[t.guro.platform,t.guro.side]),[['8',-1],['6',1]])
    for(const track of tracks)close(track.along(400),17.5)
  }
})

test('Guro locals use the middle roads until the crossovers beyond Gaebong',()=>{
  const guro=db.K1.stops.findIndex(([code])=>code==='141')
  for(const dir of [1,-1]){
    const run=runs.find(([,type,key,d,calls])=>key==='K1'&&type==='일반'&&d===dir&&
      (dir===1?calls[0]:calls.at(-1))[0]===guro)
    assert.ok(run)
    const {plan,tracks}=departure(db,'K1',run[4][0][0],dir,{run,runs,day:0,at:0})
    const track=tracks.K1[dir===1?0:1]
    const at=name=>track.stops.find(s=>plan.line.stops[s.i].name===name)
    const guil=at('구일'),gaebong=at('개봉')
    close(elevation(track.profile,guil.d),17.5)
    assert.equal(guil.side,1)
    assert.equal(guil.platform,dir===1?'3':'2')
    assert.equal(gaebong.platform,guil.platform)
    assert.equal(gaebong.side,-1)
    assert.equal(at('오류동').siding,'outer')
    const x=dir===1?-11374.7:-11377.2
    const point=track.path.find(p=>p[0]===x)
    assert.ok(point)
    assert.ok(Math.abs((point[2]-gaebong.d)*dir-906)<4)
    assert.ok(track.path.every((p,i,a)=>!i||p[2]>a[i-1][2]))
    assert.ok(!db.K1.forward.flat().some(p=>p[0]===-11374.7))
    assert.ok(!db.K1.back.flat().some(p=>p[0]===-11377.2))
  }
})
