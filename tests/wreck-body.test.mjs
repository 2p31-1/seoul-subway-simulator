import assert from 'node:assert/strict'
import {test} from 'node:test'
import {BufferAttribute,BufferGeometry} from 'three'
import {Crumple,wreckGeometry} from '../src/scene/wreck-body.ts'

const shape={length:19.5,width:3.12,height:3.75}
const damage={front:.7,rear:.3,short:.4,side:1,force:.7}
/** Side walls, roof and floor of one long panel each. */
function box(){
  const w=shape.width/2,h=shape.height,l=shape.length/2,pos=[],norm=[],index=[]
  const quad=(p,n)=>{const i=pos.length/3;pos.push(...p.flat());for(let k=0;k<4;k++)norm.push(...n.map(v=>v*32767));index.push(i,i+1,i+2,i,i+2,i+3)}
  for(const s of [-1,1])quad([[s*w,1,-l],[s*w,1,l],[s*w,h,l],[s*w,h,-l]],[s,0,0])
  quad([[-w,h,-l],[w,h,-l],[w,h,l],[-w,h,l]],[0,1,0]);quad([[-w,1,-l],[w,1,-l],[w,1,l],[-w,1,l]],[0,-1,0])
  const n=pos.length/3,g=new BufferGeometry()
  g.setAttribute('position',new BufferAttribute(new Float32Array(pos),3))
  g.setAttribute('normal',new BufferAttribute(new Int16Array(norm),3,true))
  g.setAttribute('color',new BufferAttribute(new Uint8Array(n*3).fill(200),3,true))
  g.setAttribute('railFinish',new BufferAttribute(new Uint8Array(n*4).fill(7),4))
  g.setAttribute('railSlide',new BufferAttribute(new Int16Array(n*2),2,true))
  g.setAttribute('uv',new BufferAttribute(new Float32Array(n*2),2))
  g.setIndex(index)
  return g
}
const make=(part='whole',torn=false,turned=false,glass=false)=>wreckGeometry(box(),new Crumple(shape,damage,1,torn),shape,part,turned,glass)

test('panels are divided without the number of vertices exploding',()=>{
  const g=make()
  const n=g.attributes.position.count
  assert.ok(n>150&&n<3000,String(n))
  for(const v of g.attributes.position.array)assert.ok(Number.isFinite(v))
  for(const i of g.index.array)assert.ok(i<n)
  for(let i=0;i<n;i++){
    const l=Math.hypot(...[0,1,2].map(k=>g.attributes.normal.array[i*3+k]))/32767
    assert.ok(l>.9&&l<1.01)
  }
})
test('the crushed end moves in, the middle stays where it was',()=>{
  const c=new Crumple(shape,damage,1,false),out=[0,0,0]
  c.move(0,2,-shape.length/2,out,'whole')
  assert.ok(out[2]>-shape.length/2+.3)
  c.move(0,2,.5,out,'whole')
  assert.deepEqual(out,[0,2,.5])
})
test('a broken car is parted at one ragged line',()=>{
  const c=new Crumple(shape,damage,1,true)
  for(const part of ['front','rear']){
    const p=make(part,true).attributes.position.array
    for(let i=2;i<p.length;i+=3)assert.ok(part==='front'?p[i]<c.tear+1:p[i]>c.tear-1)
  }
})
test('a car facing back is bent like one facing ahead',()=>{
  const a=make().attributes.position.array,b=make('whole',false,true).attributes.position.array
  const range=(p,k)=>{let lo=Infinity,hi=-Infinity;for(let i=k;i<p.length;i+=3){lo=Math.min(lo,p[i]);hi=Math.max(hi,p[i])}return [lo,hi]}
  const [lo,hi]=range(a,2),[lb,hb]=range(b,2)
  assert.ok(Math.abs(lo+hb)<.2&&Math.abs(hi+lb)<.2)
})
test('most panes of a badly bent car are gone',()=>{
  const whole=make().index.count,rest=make('whole',false,false,true).index.count
  assert.ok(rest<whole*.95)
})
