import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import db from '../public/data/seoul.json' with {type:'json'}
import index from '../public/audio/regions.json' with {type:'json'}
import {RailMixer} from '../public/audio/rail.js'
import {acousticFrame} from '../src/audio.ts'
import {Course} from '../src/course.ts'
import {Simulation} from '../src/simulation.ts'
import {BrakeBlend,compressorCar} from '../src/seoul/brake-blend.ts'
import {departure} from '../src/seoul/network.ts'
import {turnoutsBetween} from '../src/seoul/turnouts.ts'
import {getTrainSpec} from '../src/train/fleet.ts'

const hz=24000
function trip(key,station,dir=1){
  const {plan,tracks}=departure(db,key,db[key].stops.findIndex(s=>s[1]===station),dir)
  return new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
}
function mixer(code,number){
  const wav=readFileSync('public/audio/field.wav')
  return new RailMixer(hz,{code,number,length:20,index,pcm:wav.buffer.slice(wav.byteOffset,wav.byteOffset+wav.byteLength)})
}
const still={type:'frame',rate:1,paused:false,volume:.74,camera:'passenger',station:0,tunnel:0,curve:0,power:0,brake:0,regen:0,air:0,
  cutOut:false,carIndex:3,motor:true,cylinder:0,side:1,doors:0,drive:true,notch:0,half:100,earOffset:0,passing:Infinity}
/** The mixer's output for `frame(at)`, sent twenty times a second. */
function play(mix,seconds,frame){
  const l=new Float32Array(hz*seconds),r=new Float32Array(hz*seconds)
  for(let i=0,k=0;i<l.length;i+=128){
    if(i*20>=k*hz){mix.receive({...still,at:k/20,...frame(k/20)});k++}
    mix.now=i/hz
    mix.render(l,r,i,Math.min(128,l.length-i))
  }
  return [l,r]
}
const level=x=>Math.sqrt(x.reduce((n,v)=>n+v*v,0)/x.length)

test('turnouts are where the scene lays its switches',()=>{
  const c=trip('K1','도봉산').course,st=c.stations.find(s=>s.stop.name==='도봉산')
  const near=turnoutsBetween(c,st.d-300,st.d+300)
  // Trains stop at the middle pair of Dobongsan, so the loop leaves on the
  // outer side: a crossing 56 m inside the toe at either end.
  assert.deepEqual(near.map(t=>[Math.sign(t.frog-t.toe),t.side,t.turn]),[[1,-1,0],[-1,-1,0]])
  for(const t of near){
    assert.ok(Math.abs(Math.abs(t.toe-st.d)-264)<6&&Math.abs(Math.abs(t.frog-st.d)-211)<3)
    assert.ok(t.number>=8&&t.number<=18)
  }
  // The depot road at Gaehwa and the scissors outside it.
  const gaehwa=trip('K9','개화').course
  assert.equal(turnoutsBetween(gaehwa,150,400).length,3)
  // The crossovers east of Seongsu, only on the player's own road.
  const loop=trip('K2','시청').course,seongsu=loop.stations.find(s=>s.stop.name==='성수').d
  assert.equal(turnoutsBetween(loop,seongsu+100,seongsu+260).length,4)
  // The through tracks between the platforms of Line 1 at Geumjeong run into
  // its own pair at either end. Line 4 keeps clear of them.
  const south=trip('K1D','금정').course,geumjeong=south.stations.find(s=>s.stop.name==='금정').d
  assert.deepEqual(turnoutsBetween(south,geumjeong-260,geumjeong+260).map(t=>[Math.sign(t.frog-geumjeong),Math.sign(t.toe-t.frog),t.side]),[[-1,-1,1],[1,1,1]])
  const four=trip('K4','금정').course,shared=four.stations.find(s=>s.stop.name==='금정').d
  assert.equal(turnoutsBetween(four,shared-260,shared+260).length,0)
  // The EverLine: two crossovers at Samga, and the depot roads only from the
  // track to Everland.
  for(const [dir,count] of [[1,4],[-1,2]]){
    const c=trip('Kk','초당',dir).course,samga=c.stations.find(s=>s.stop.name==='삼가').d
    assert.equal(turnoutsBetween(c,samga-420,samga+420).length,count)
  }
  // A plain double track underground, and trains on rubber tyres.
  assert.deepEqual(turnoutsBetween(trip('K8','천호').course,0,40000),[])
  // The middle roads at Banghwa and Sangil-dong join at the ends of the islands.
  const five=trip('K5','광화문').course
  assert.deepEqual(turnoutsBetween(five,0,50000).map(t=>five.nearest(t.frog).stop.name),['방화','상일동','상일동'])
  assert.deepEqual(turnoutsBetween(trip('Kn','샛강').course,0,7000),[])
  // Asking in pieces finds each of them once.
  const all=turnoutsBetween(c,0,c.length),parts=new Set()
  for(let a=0;a<c.length;a+=90)for(const t of turnoutsBetween(c,a,a+90))parts.add(t)
  assert.equal(parts.size,all.length)
  assert.ok(all.length>30)
})

test('each axle knocks at the blades, the guard rail and twice at the crossing',()=>{
  const speed=15,t={toe:60,frog:95,side:1,turn:0,number:10}
  const strikes=(car,extra={})=>{
    const mix=mixer('K3','312'),out=[],strike=mix.strike.bind(mix)
    mix.strike=(key,...rest)=>{out.push([mix.now,key]);strike(key,...rest)}
    play(mix,9,at=>({speed,position:at*speed,carIndex:car,turnouts:[{...t,...extra}]}))
    return out
  }
  const middle=strikes(3)
  assert.equal(middle.length,8*4)
  const {axles,ahead}=mixer('K3','312')
  const expected=[...axles,...ahead].flatMap(x=>[t.toe,t.frog-2.6,t.frog-.27,t.frog+.27].map(d=>(d-x)/speed)).sort((a,b)=>a-b)
  for(const [i,[at]] of middle.entries())assert.ok(Math.abs(at-expected[i])<.03,at+' vs '+expected[i])
  // Nothing rolls before the first car or behind the last one.
  assert.equal(strikes(0).length,6*4)
  assert.equal(strikes(9).length,6*4)
  const calm=play(mixer('K3','312'),9,at=>({speed,position:at*speed,turnouts:[]}))[0]
  const knocked=play(mixer('K3','312'),9,at=>({speed,position:at*speed,turnouts:[t]}))[0]
  const from=Math.round(hz*5.75),to=Math.round(hz*6.05)
  assert.ok(level(knocked.subarray(from,to))>1.6*level(calm.subarray(from,to)))
  // Only the curved road rocks the car and squeals.
  const swayed=turn=>{
    const mix=mixer('K3','312')
    let most=0
    const turnouts=mix.turnouts.bind(mix)
    mix.turnouts=(...a)=>{turnouts(...a);most=Math.max(most,Math.abs(mix.sway))}
    play(mix,9,at=>({speed,position:at*speed,turnouts:[{...t,turn}]}))
    assert.ok(Math.abs(mix.sway)<.05)
    return most
  }
  assert.equal(swayed(0),0)
  assert.ok(swayed(1)>.7&&swayed(-1)>.7)
})

test('a train crossing the points at Dobongsan is heard there',()=>{
  const sim=trip('K1','도봉산'),mix=mixer('K1','312025'),hits=[]
  sim.phase='driving';sim.doors=sim.buzzer=0;sim.speed=12
  const strike=mix.strike.bind(mix)
  mix.strike=(...a)=>{hits.push([a[0],mix.position]);strike(...a)}
  const l=new Float32Array(128),r=new Float32Array(128)
  for(let i=0;i<hz*28;i+=128){
    sim.notch=1
    sim.step(128/hz)
    if(i%(128*9)===0)mix.receive(acousticFrame(sim,'cab',false,.74,1))
    mix.render(l,r,0,128)
  }
  const st=sim.course.stations.find(s=>s.stop.name==='도봉산')
  const [exit]=turnoutsBetween(sim.course,st.d+150,st.d+290)
  const first=hits.find(h=>h[0]==='seam1')
  assert.ok(first&&Math.abs(first[1]+mix.axles[0]-exit.frog)<1.5)
})

test('the compressors run between the governor limits and stand still without supply',()=>{
  const blend=new BrakeBlend(getTrainSpec('K2'))
  const seen=[]
  for(let k=0;k<4000;k++){
    // A stop every 40 s.
    const phase=k*.05%40
    blend.update(.05,phase>30?.7:0,phase>30?5:40,false,true)
    const low=Math.min(...blend.cars.map(c=>c.mr)),was=seen.at(-1)?.on??false
    if(blend.compressor!==was)seen.push({on:blend.compressor,low})
  }
  assert.ok(seen.length>=4)
  for(const {on,low} of seen)assert.ok(on?low<850&&low>820:low>=900,on+' '+low)
  while(!blend.compressor)for(const demand of [1,0])blend.update(.05,demand,3,false,true)
  blend.update(.05,0,0,false,false)
  assert.equal(blend.compressor,false)
  blend.update(.05,0,0,false,true)
  assert.equal(blend.compressor,true)
})

test('the pump is heard from its car, near and far, and blows off when it stops',()=>{
  const sim=trip('K2','시청'),L=sim.course.lengthOfCar
  assert.deepEqual(Array.from({length:10},(_,i)=>i).filter(i=>compressorCar(10,i)),[0,5,9])
  const at=(car,camera='passenger')=>acousticFrame(sim,camera,false,1,1,car)
  assert.equal(at(0).pump,false)
  assert.ok(Math.abs(at(0).pumpAt)<1e-6&&Math.abs(at(4).pumpAt+L)<1e-6&&Math.abs(at(8).pumpAt+L)<1e-6)
  assert.ok(Math.abs(at(0,'cab').pumpAt+.4*L)<1e-6)
  for(const [code,number] of [['K4','4'],['K1','312025'],['Kl','1']]){
    const heard=(pumpAt,on)=>play(mixer(code,number),5,t=>({speed:0,position:0,pumpAt,pump:on&&t>=1&&t<3.5}))[0]
    const none=heard(0,false),near=heard(0,true),far=heard(60,true)
    const part=(x,a,b)=>x.subarray(a*hz,b*hz)
    const extra=(x,a,b)=>level(part(x,a,b).map((v,i)=>v-part(none,a,b)[i]))
    assert.equal(extra(near,0,1),0)
    assert.ok(level(part(near,2,3.4))>1.05*level(part(none,2,3.4)),code)
    assert.ok(extra(far,2,3.4)<.1*extra(near,2,3.4),code)
  }
  const mix=mixer('K4','4')
  let blown=0,run=false
  const compressor=mix.compressor.bind(mix)
  mix.compressor=(...a)=>{const was=mix.purge;compressor(...a);blown+=was&&!mix.purge?1:0;run||=mix.pumpSpin>.9}
  play(mix,6,t=>({speed:0,position:0,pumpAt:0,pump:t>=1&&t<3}))
  assert.ok(run&&blown===1&&mix.pumpSpin===0)
})
