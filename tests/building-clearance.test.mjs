import assert from 'node:assert/strict'
import {test} from 'node:test'
import {gunzipSync} from 'node:zlib'
import {readFileSync} from 'node:fs'
import ways from '../public/data/seoul-campus.json' with {type:'json'}
import {campusNetwork} from '../src/scene/campus.ts'
import {hanyangRoads} from '../src/scene/hanyang-seoul.ts'
import {fitBuilding,insideBuilding} from '../src/scene/building-clearance.ts'
import {Skyline} from '../src/scene/cityscape.ts'
import {seoulBuildingHeight} from '../src/scene/seoul-facades.ts'

test('Hanyang street fronts clear the full sidewalk and campus stair flights',()=>{
  const read=name=>JSON.parse(gunzipSync(readFileSync(`public/data/seoul-${name}.bin`)))
  const roads=hanyangRoads(campusNetwork(read('streets')[0],ways))
  const sites=new Set(['5747,1116','5750,1054','5740,1032','5831,1047','5823,1107'])
  const blocks=read('buildings').filter(([x,z])=>sites.has(`${x},${z}`)).map(row=>fitBuilding(row,roads))
  assert.equal(blocks.length,sites.size)
  for(const key of ['22,4','23,4']){
    for(const [x,z,u,v,w,,f,b,,salt] of roads[key]){
      if((f||b)&&salt!==242)continue
      const len=Math.hypot(u-x,v-z),dx=(u-x)/len,dz=(v-z)/len
      for(let i=0;i<=Math.ceil(len);i++){
        const t=Math.min(i,len)
        for(const q of [-w/2,0,w/2,w/2+(salt===242?2.66:0)]){
          for(const block of blocks)assert.ok(!insideBuilding(block,x+dx*t-dz*q,z+dz*t+dx*q),
            `building ${block[0]},${block[1]} obstructs ${x},${z}–${u},${v}`)
        }
      }
    }
  }
})

test('Mangu-ro at Hoegi retains the two rail-side homes without obstructing buses',()=>{
  const homes=[
    [6936,-2512,18,11,-378,33,1,9,0,[-10,-1,-6,8,10,2,7,-7,5,-8,0,-6,1,-5]],
    [6971,-2527,45,12,-349,54,1,12,0,[-23,3,-19,13,23,-2,20,-10,-12,2,-14,-2]]
  ]
  const segments=[[7007,-2525,6983,-2517],[6983,-2517,6960,-2508],[6960,-2508,6948,-2504],
    [6948,-2504,6937,-2498],[6937,-2498,6918,-2485]].map(r=>[...r,20,0,6,0])
  const roads={'27,-11':segments}
  for(const home of homes){
    const fit=fitBuilding(home,roads)
    assert.notEqual(home,fit)
    assert.deepEqual(fit.slice(0,9),home.slice(0,9))
    assert.ok(insideBuilding(fit,home[0],home[1]))
    for(const [x,z,a,b] of segments){
      const length=Math.hypot(a-x,b-z)
      for(let i=0;i<fit[9].length;i+=2){
        const u=home[0]+fit[9][i]-x,v=home[1]+fit[9][i+1]-z
        const t=Math.max(0,Math.min(1,(u*(a-x)+v*(b-z))/length**2))
        assert.ok(Math.hypot(u-t*(a-x),v-t*(b-z))>10)
      }
    }
  }
})

test('a street extension, pedestrian lane or bridge does not clip a separate building',()=>{
  const row=[10,10,13,8,0,24]
  const roads={'0,0':[[20,10,47,10,12,0,2,2],[0,9,20,9,5,0,0,0],[0,7,20,7,8,1,1,1]]}
  assert.equal(fitBuilding(row,roads),row)
})

test('roof follows road setbacks, crosses tile edges and uses the facade height estimate',()=>{
  const city=new Skyline({}, {}, {})
  const row=[175,10,16,16,0,0]
  city.all.set('0,0',[row])
  city.land={ground:()=>32,buildingRoads:{'0,0':[[100,2,200,2,8,0,1,1]]}}
  assert.equal(city.roof(178,12),32+seoulBuildingHeight(row))
  assert.equal(city.roof(178,3),-Infinity)
  assert.equal(city.roof(186,12),-Infinity)
})
