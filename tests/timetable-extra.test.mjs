import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {departures,local} from '../src/seoul/service.ts'

function load(key,day){
  const file=new URL(`../public/data/service/${key}-${day}.bin`,import.meta.url)
  return JSON.parse(gunzipSync(readFileSync(file)))
}

// Shinbundang SBL4021, 2026-11-06. The operator publishes station departure
// minutes only. Verify those minutes independently of the estimated seconds.
for(const day of [0,1]){
  test('Shinbundang station departures and short turns, day '+day,()=>{
    const runs=load('Kg',day)
    assert.equal(runs.length,day?267:332)
    assert.equal(new Set(runs.map(r=>r[0])).size,runs.length)
    const times=(i,d)=>departures(runs,'Kg',i,d,day).map(({run,at})=>
      [Math.floor(run[4][at][2]/60),run[4].at(-1)[0]])
    assert.deepEqual(times(0,1).slice(0,3),[[330,15],[day?343:342,15],[356,15]])
    assert.deepEqual(times(0,1).slice(-2),day?[[1417,8],[1429,8]]:[[1450,8],[1462,8]])
    assert.deepEqual(times(15,-1).at(-1),[day?1401:1437,0])
    assert.deepEqual(times(8,1)[0],[340,15])
    assert.deepEqual(times(8,-1)[0],[330,0])
    assert.equal(times(0,1).filter(([,end])=>end===8).length,4)
    assert.equal(times(15,-1).filter(([,end])=>end===8).length,day?0:1)

    for(let i=0;i<16;i++){
      const change=day?32:0
      assert.equal(times(i,1).length,i===15?0:(i<8?165:162)-change)
      assert.equal(times(i,-1).length,i===0?0:(i<8?165:i===8?164:162)-change)
    }
    for(const run of runs){
      const [id,kind,key,dir,calls]=run
      assert.match(id,/^DX\d{3}$/)
      assert.equal(kind,'일반·추정')
      assert.ok(local(run))
      assert.equal(key,'Kg')
      assert.equal(calls[0][1],0)
      assert.equal(calls.at(-1)[2],0)
      for(let j=1;j<calls.length;j++){
        const [station,arr,dep]=calls[j]
        assert.equal(station,calls[j-1][0]+dir)
        assert.ok(arr>calls[j-1][2])
        if(j<calls.length-1)assert.ok(dep>arr)
      }
    }
  })
}

// Both SAT and END in Seoul Metro's 2026-09-01 file still have these short
// intervals. Keep the supplied times, including the second visit to Seongsu.
test('Line 2 holiday intervals follow the published source',()=>{
  const runs=load('K2',1)
  const calls=id=>runs.find(r=>r[0]===id&&r[2]==='K2')[4]
  assert.deepEqual(calls('S2118').slice(13,15),[[23,36540,36570],[24,36600,36630]])
  assert.deepEqual(calls('S2052').slice(-2),[[9,29910,29940],[10,29970,0]])
})
