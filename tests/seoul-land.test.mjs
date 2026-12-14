import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {decodeCover,coverAt} from '../src/seoul/cover.ts'
import db from '../public/data/seoul.json' with {type:'json'}

const file=path=>readFileSync(new URL('../public/data/'+path,import.meta.url))
const read=name=>JSON.parse(gunzipSync(file('seoul-'+name+'.bin')))

test('Seoul terrain coverage, elevation continuity and image tile borders',()=>{
  const dem=read('dem'),cover=decodeCover(gunzipSync(file('seoul-cover.bin')).buffer)
  const cells=new Set()
  for(const r of Object.values(db))for(const legs of [r.forward,r.back]){
    for(const leg of legs)for(const [x,z] of leg)cells.add(Math.floor(x/4096)+','+Math.floor(z/4096))
  }
  for(const k of cells)assert.ok(dem[k],'Missing terrain at '+k)
  for(const [k,grid] of Object.entries(dem)){
    const [i,j]=k.split(',').map(Number)
    assert.equal(grid.length,65*65)
    assert.ok(grid.every(Number.isFinite))
    assert.equal(cover[k].length,256*256)
    assert.ok(cover[k].every(n=>n>=0&&n<=4))
    const webp=file('satellite/'+i+'_'+j+'.webp')
    assert.equal(webp.toString('ascii',8,12),'WEBP')
    assert.equal(webp.toString('ascii',12,16),'VP8 ')
    assert.equal(webp.readUInt16LE(26)&16383,386)
    assert.equal(webp.readUInt16LE(28)&16383,386)
    const right=dem[(i+1)+','+j],below=dem[i+','+(j+1)]
    for(let n=0;n<=64;n++){
      if(right)assert.equal(grid[n*65+64],right[n*65])
      if(below)assert.equal(grid[64*65+n],below[n])
    }
  }
})

test('Yongsan has station tracks, roads and the Han river beyond the platform',()=>{
  const [roads]=read('streets'),tracks=read('yards'),cover=decodeCover(gunzipSync(file('seoul-cover.bin')).buffer)
  assert.ok(roads['-6,16'].length)
  assert.ok(tracks['-6,16'].length>20)
  const water=coverAt(cover,-2700,5000)
  assert.equal(water,1)
})
