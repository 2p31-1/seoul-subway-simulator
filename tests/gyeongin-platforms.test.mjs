import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {gyeonginPlatform} from '../src/seoul/gyeongin-platforms.ts'
import {departure} from '../src/seoul/network.ts'

const db=JSON.parse(readFileSync('public/data/seoul.json','utf8'))
const twins='개봉 오류동 온수 역곡 소사 부천 중동 송내 부개 부평 백운 동암 간석 주안 도화 제물포 도원 동인천'.split(' ')
const express='개봉 역곡 부천 송내 부평 동암 주안 제물포 동인천'.split(' ')

test('All 18 twin-island stations have local faces outside and express tracks inside',()=>{
  const widths=[8.86,6.50,8.87,7.77,7.54,6.99,7.37,10.18,6.87,8.50,7.94,6.86,9.62,8.36,6.22,6.22,7.26,5.90]
  for(const [i,name] of twins.entries()){
    const [code]=db.K1.stops.find(([,n])=>n===name)
    for(const [dir,fast,platform] of [[1,false,'4'],[1,true,'3'],[-1,true,'2'],[-1,false,'1']]){
      assert.deepEqual(gyeonginPlatform(code,dir,fast),{
        layout:'twin',parallel:true,width:widths[i],platform,
        side:fast?-1:1,siding:fast?'inner':'outer'
      },name)
    }
  }
  for(const code of ['141','142','162','P143'])assert.equal(gyeonginPlatform(code,1,false),undefined)
})

test('Incheon uses the terminal island, excluding the third face from regular service',()=>{
  for(const dir of [1,-1]){
    const face=gyeonginPlatform('161',dir,false)
    assert.deepEqual(face,{layout:'island',parallel:false,width:6.86,platform:dir===1?'1':'2',side:1,siding:undefined})
  }
})

test('Booked Gyeongin roads follow stops, including Guro locals and Gyeongwon rapids',()=>{
  for(const day of [0,1]){
    const runs=JSON.parse(gunzipSync(readFileSync(`public/data/service/K1-${day}.bin`)))
    const patterns=[['급행','용산','동인천'],['일반','구로','인천'],['일반','동두천','인천']]
    if(day===0)patterns.push(['경원 급행','동두천','인천'])
    for(const [type,start,end] of patterns)for(const dir of [1,-1]){
      const name=i=>db.K1.stops[i][1]
      const run=runs.find(([,t,k,d,calls])=>k==='K1'&&t===type&&d===dir&&
        name(calls[0][0])===(dir===1?start:end)&&name(calls.at(-1)[0])===(dir===1?end:start))
      assert.ok(run,`${day} ${type} ${start} ${end} ${dir}`)
      const {tracks}=departure(db,'K1',run[4][0][0],dir,{run,runs:[run],day,at:0})
      const track=tracks.K1[dir===1?0:1]
      const stops=track.stops.filter(s=>twins.includes(name(s.i))&&track.service.times[s.i])
      const expected=type==='급행'?express:twins
      assert.deepEqual(stops.map(s=>name(s.i)),dir===1?expected:expected.toReversed())
      if(end==='인천'){
        const terminal=track.stops.find(s=>name(s.i)==='인천')
        assert.deepEqual([terminal.layout,terminal.platform,terminal.side,terminal.parallel],
          ['island',dir===1?'1':'2',1,false],run[0]+' 인천')
      }
      for(const s of stops){
        const inner=type==='급행'||start==='구로'&&name(s.i)==='개봉'
        const platform=dir===1?(inner?'3':'4'):(inner?'2':'1')
        assert.deepEqual([s.layout,s.platform,s.side],['twin',platform,inner?-1:1],run[0]+' '+name(s.i))
      }
    }
  }
})
