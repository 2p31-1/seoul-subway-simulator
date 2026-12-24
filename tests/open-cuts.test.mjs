import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import test from 'node:test'
import {fileURLToPath} from 'node:url'
import levels from '../native/metal/src/port/data/surface-levels.json' with {type:'json'}

// 남위례와 검바위에서는 옹벽이 땅보다 18 m, 10 m 높게 서 있었다.
test('walls of open cuts end near the land behind them and hold no earth or street inside, on Lines 1, 2, 4, 7, 8, Incheon Line 2 and the airport line',()=>{
  const run=spawnSync(process.execPath,[fileURLToPath(new URL('../scripts/seoul/audit-cuts.mjs',import.meta.url)),'K1','K1S','K1G','K2','K4','K7','K8','Kb','Ke'],{encoding:'utf8'})
  assert.equal(run.status,0,run.stderr)
  for(const row of run.stdout.trim().split('\n').map(JSON.parse)){
    if(row.key!=='K1G')assert.ok(row.walls>100,row.key)
    assert.equal(row.buried,0,row.key)
    assert.equal(row.roads,0,row.key)
    // West of Digital Media City the airport line has railings and no walls.
    // Land raised there would stand in the open. One sample behind Dangsan does.
    assert.ok(row.open<=8,JSON.stringify(row))
    // The opening meets the walls that are drawn. Near Namwirye they stand
    // further out, and turf hung in the air before them. Bends leave a lip.
    assert.ok(row.ledge<=(row.key==='K8'?0:56),JSON.stringify(row))
    // Before the opening closed at its own width, the land had holes where walls end.
    assert.equal(row.hole,0,row.key)
    // Deep mouths are sunk in the ground. On the hills of Line 1 up to 8.8 m still shows.
    assert.ok(row.most<(/^K1/.test(row.key)?9:6),JSON.stringify(row))
  }
})
test('levels between stations read the same from both ends',()=>{
  for(const [id,rows] of Object.entries(levels)){
    const [line,from,to]=id.split(' '),back=levels[[line,to,from].join(' ')]
    assert.ok(rows.length>1&&rows[0][0]===0&&rows.at(-1)[0]===1,id)
    for(let i=1;i<rows.length;i++)assert.ok(rows[i][0]>rows[i-1][0],id)
    assert.deepEqual(back.toReversed().map(([u,y])=>[+(1-u).toFixed(4),y]),rows,id)
  }
})
// 수색에서는 땅만 14 m까지 올라와 낮은 난간 너머가 비고 측선이 묻혔다.
test('the open stretch west of Digital Media City keeps its low ground',async()=>{
  const {scenery}=await import('../scripts/seoul/audit-sidetracks.mjs')
  for(const dir of [1,-1]){
    const land=scenery('Ke',dir,undefined,false),c=land.c
    const d=c.stations.find(s=>s.stop.name==='디지털미디어시티').d+c.dir*1780
    assert.equal(c.tunnel(d),false)
    const p=c.frame(d)
    for(const x of [-15,-9,9,15])assert.ok(land.ground(p.x-p.dz*x,p.z+p.dx*x)<p.y-.3,dir+' '+x)
  }
})
