import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {seoulNetwork} from '../src/seoul/network.ts'
import {metroKit,wallKit} from '../src/scene/stations/metro-kit.ts'
import {exitNumbers,paintWayOut,wayOut} from '../src/scene/stations/line34-boards.ts'

const net=seoulNetwork(db)

test('Wall fittings stand between the posters and clear of the benches',()=>{
  for(const s of [-1,1])for(const dir of [-1,1])for(const turn of [0,1,2]){
    const spots=[],boards=[]
    for(let slot=-20;slot<=20;slot++){
      const d=slot*4.7*dir,name=(slot*dir+21+turn)%3===1
      const put=(at,x,w,l)=>{
        assert.ok((x-.5*w*s)*s>-.01&&x*s+w/2<.5,'depth '+x)
        spots.push([at-l/2,at+l/2,x*s+w/2,slot])
      }
      const b={kit:{has:()=>true},ownSign(){},box:(_k,at,x,y,w,h,l)=>{assert.ok(y-h/2>-.001&&y+h/2<2.4);if(l>.05)assert.ok(y+h/2<1.86||l>3,'under the wall map '+(y+h/2));if(l>3)boards.push([slot,y+h/2,y-h/2]);else put(at,x,w,l)},
        pole:(_k,at,x,_y,r)=>put(at,x,2*r,2*r),face:(_k,_d,_x,_y,_w,_h,yaw)=>assert.equal(Math.sign(yaw),s)}
      wallKit(b,slot,d,0,s,0,name?2.05:undefined,dir)
    }
    assert.ok(spots.length>20&&boards.length>2)
    for(const [lo,hi,,slot] of spots){
      const mid=(slot+.5)*4.7*dir
      assert.ok(lo>mid-.8&&hi<mid+.8,[slot,lo-mid,hi-mid].join(' '))
      for(const off of [-37.6,-18.8,18.8,37.6])assert.ok(hi<off-1.45||lo>off+1.45,slot+' bench '+off)
    }
    for(const [slot,top,foot] of boards){assert.ok(top<2.06&&foot>.8);assert.ok(slot%4!==0)}
  }
})

test('The common fittings stay with the older metro sections',()=>{
  const on=line=>line.stops.filter(s=>metroKit(line,s.code)).map(s=>s.code)
  assert.equal(on(net.K3)[0],'320');assert.equal(on(net.K3).at(-1),'349')
  assert.equal(on(net.K4)[0],'413');assert.equal(on(net.K4).at(-1),'434')
  assert.ok(!on(net.K4).includes('431'));assert.equal(on(net.K2).length,0)
})

test('Way out boards name the exits of the station inside their white field',()=>{
  assert.deepEqual(exitNumbers('수유'),[1,2,3,4,5,6,7,8])
  for(const line of [net.K3,net.K4])for(const {code,name} of line.stops)if(wayOut(line,code)){
    const words=[]
    const p=new Proxy({fillText(value,x,y,width){words.push({value,x,y,width,size:+/(\d+(?:\.\d+)?)px/.exec(this.font)[1]})}},{get:(o,k)=>o[k]??(()=>{})})
    paintWayOut(p,name,false)
    const list=exitNumbers(name)
    for(const n of list)assert.equal(words.filter(w=>w.value===''+n).length,1,name+n)
    for(const w of words){
      const half=Math.min(w.width,w.size*w.value.length*(/\d/.test(w.value)?.62:1))/2,white=/\d|출구/.test(w.value)
      assert.ok(w.x-half>(white?160:544)&&w.x+half<(white?546:1010),[name,w.value,w.x,half].join(' '))
    }
    // The words do not run over the last number of their row.
    const tail=words.find(w=>w.value==='번 출구'),nums=words.filter(w=>/^\d+$/.test(w.value)&&Math.abs(w.y-2-tail?.y)<12)
    if(tail)for(const w of nums)assert.ok(w.x+w.size*.5<tail.x-tail.width/2+16,[name,w.value,w.x,tail.x].join(' '))
  }
})
