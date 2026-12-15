import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {coverAt,decodeCover} from '../src/seoul/cover.ts'
import {woodland} from '../src/scene/woodland.ts'

const bin=name=>gunzipSync(readFileSync(new URL('../public/data/seoul-'+name+'.bin',import.meta.url)))
const points=JSON.parse(bin('woodland'))

test('wooded slopes are distinct from paddy edges and the Jangam and Cheongdam riverbanks',()=>{
  const planted=(x,z)=>points[Math.floor(x/250)+','+Math.floor(z/250)]?.some(([a,b])=>a===x&&b===z)??false
  assert.ok(planted(8248,-57976))     // Yeoncheon
  assert.ok(planted(35656,-14008))    // Daeseong-ri, OSM relation 9660878
  assert.ok(planted(-42264,7192))     // Airport Railroad, OSM relation 7095235
  assert.ok(planted(-35432,2792))     // Yeongjong shore, OSM way 1509406667
  assert.ok(!planted(8456,-56664))    // Green in July but surrounded by cropland
  assert.ok(!planted(6280,-14312))    // Jungnangcheon, OSM relation 16259781
  assert.ok(!planted(7688,4984))      // Han River, OSM relation 152336
})

test('woodland additions have one near-tile owner and stay inside a tree-cover cell',()=>{
  const bytes=bin('cover')
  const cover=decodeCover(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength))
  const all=new Set()
  for(const [key,rows] of Object.entries(points)){
    const [i,j]=key.split(',').map(Number)
    const sample=()=>{
      const placed=[]
      woodland(points,cover,i,j,(x,z,h,w,seed)=>placed.push([x,z,h,w,seed()]))
      return placed
    }
    const trees=sample()
    assert.equal(trees.filter(t=>t[2]>=4).length,rows.length)
    assert.ok(trees.length>=rows.length*2&&trees.length<=rows.length*3)
    assert.deepEqual(sample(),trees)
    let cx,cz
    for(const [x,z,height,width] of trees){
      if(height>=4){
        cx=x;cz=z
        assert.equal(Math.floor(x/250),i)
        assert.equal(Math.floor(z/250),j)
      }
      assert.ok(!all.has(x+','+z))
      all.add(x+','+z)
      assert.ok(height>0&&width>0)
      assert.equal(coverAt(cover,x,z),2)
      const radius=.63*width
      for(const sign of [-1,1]){
        assert.equal(Math.floor((x+sign*radius)/16),Math.floor(cx/16))
        assert.equal(Math.floor((z+sign*radius)/16),Math.floor(cz/16))
      }
    }
  }
  assert.ok(all.size>0)
})

test('a later cover update can suppress an old planting on either side of a tile seam',()=>{
  const points={'-1,0':[[-8,8]],'0,0':[[8,8]]}
  const west=new Uint8Array(65536),east=new Uint8Array(65536)
  const cover={'-1,0':west,'0,0':east}
  const placed=[]
  const visit=i=>woodland(points,cover,i,0,(x,z,h)=>{if(h>=4)placed.push([x,z])})
  west[255]=2
  for(const value of [0,1,3,4]){
    east[0]=value
    visit(0)
  }
  visit(-1)
  assert.deepEqual(placed,[[-8,8]])
  west[255]=1
  east[0]=2
  visit(-1)
  visit(0)
  assert.deepEqual(placed,[[-8,8],[8,8]])
})
