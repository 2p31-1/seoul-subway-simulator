// node scripts/seoul/audit-turnouts.mjs [K1 K2 …]
// Which roads part from the player's own according to the rails the scene
// draws, against the list the sound of the train goes by
// (src/seoul/turnouts.ts). One line per difference, totals on stderr.
import {MeshBasicMaterial} from 'three'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {Course} from '../../src/course.ts'
import {departure} from '../../src/seoul/network.ts'
import {turnoutsBetween} from '../../src/seoul/turnouts.ts'
import {Batch} from '../../src/scene/geometry.ts'
import {Station} from '../../src/scene/station.ts'
import {trackSection} from '../../src/scene/way.ts'
import {vergeLand} from '../../src/scene/verge.ts'
import {scenery} from './audit-sidetracks.mjs'
import {journeys} from './journeys.mjs'

const pen=new Proxy(function(){},{get:(_,k)=>k===Symbol.toPrimitive?()=>0:k==='width'?10:k==='data'?new Uint8ClampedArray(4):pen,apply:()=>pen,set:()=>true})
globalThis.document??={documentElement:{lang:'ko'},createElement:()=>({width:1,height:1,style:{},getContext:()=>pen,addEventListener(){}})}
globalThis.Path2D??=class{moveTo(){}lineTo(){}arc(){}closePath(){}rect(){}addPath(){}bezierCurveTo(){}quadraticCurveTo(){}ellipse(){}roundRect(){}}
globalThis.Image??=class{}
const material=new MeshBasicMaterial()
const kit={tile:new Proxy({},{get:()=>1}),has:key=>key!=='Seoul foliage',material:()=>material,ownSign(){},dropSign(){},sign(){},keep:x=>x,set(){},remove(){},add(){}}
let heads=[]
Batch.prototype.sweep=function(key,a,z,points,color,tile,step,shift,_lum,_banked,_stretch,_origin,height){
  if(key!=='chrome'&&key!=='steel'||z<=a)return
  const xs=points.map(p=>p[0]),top=Math.max(...points.map(p=>p[1])),width=Math.max(...xs)-Math.min(...xs)
  if(top<.02&&top>-.005&&width>.05&&width<.1)
    heads.push({a,z,x:xs.reduce((t,x)=>t+x,0)/xs.length,shift:shift??(()=>0),height})
}
Batch.prototype.add=Batch.prototype.quad=()=>{}
Batch.prototype.finish=function(){return this}

const totals={journeys:0,drawn:0,listed:0,missing:0,silent:0}
for(const {key,dir,start,booking} of journeys(process.argv.slice(2),false)){
  const {plan,tracks}=departure(db,key,start,dir,booking),land=scenery(key,dir,booking)
  const c=land?.c??new Course(plan.line,dir,tracks)
  if(land)vergeLand.set(c,{plantingClear:()=>true,ground:(x,z)=>land.ground(x,z),joins:(i,j,near)=>land.joins(i,j,near)})
  const g=c.line.train.gauge+.067
  heads=[]
  for(let a=0;a<c.length;a+=60)trackSection(c,kit,a,Math.min(c.length,a+60))
  for(const s of c.stations)try{new Station(c,kit,s,{},{add(){}})}catch{}
  // Two heads of one sweep pair a gauge apart are a road.
  const found=[]
  for(let i=0;i<heads.length;i++)for(let j=i+1;j<Math.min(heads.length,i+4);j++){
    const l=heads[i],r=heads[j]
    if(l.a!==r.a||l.z!==r.z)continue
    if([l.a,(l.a+l.z)/2,l.z].some(d=>Math.abs(Math.abs(r.x+r.shift(d)-l.x-l.shift(d))-g)>.05))continue
    let last,from
    for(let k=0;l.a+k*.5<l.z+.5;k++){
      // Sections meet at their ends, so look at the very last point as well.
      const d=Math.min(l.z,l.a+k*.5)
      const x=(l.x+l.shift(d)+r.x+r.shift(d))/2,side=Math.sign(x)
      if(last!==undefined&&(Math.abs(last)-g)*(Math.abs(x)-g)<0&&last*x>0&&Math.abs(l.height?.(d,l.x,0)??0)<.4)found.push({d,side,slope:(x-last)/(d-from)})
      last=x;from=d
    }
  }
  const drawn=[]
  for(const f of found.sort((p,q)=>p.d-q.d))if(!drawn.some(o=>o.side===f.side&&Math.abs(o.d-f.d)<3))drawn.push(f)
  const listed=turnoutsBetween(c,0,c.length)
  const where=d=>{const s=c.nearest(d);return s.stop.name+(d<s.d?'':'+')+Math.round(d-s.d)}
  totals.journeys++;totals.drawn+=drawn.length;totals.listed+=listed.length
  for(const f of drawn)if(!listed.some(t=>t.side===f.side&&Math.abs(t.frog-f.d)<3)){totals.missing++;console.log(JSON.stringify({key,dir,kind:'missing',d:+f.d.toFixed(1),side:f.side,where:where(f.d)}))}
  for(const t of listed)if(!drawn.some(f=>t.side===f.side&&Math.abs(t.frog-f.d)<3)){totals.silent++;console.log(JSON.stringify({key,dir,kind:'not drawn',d:+t.frog.toFixed(1),side:t.side,where:where(t.frog)}))}
}
console.error(JSON.stringify(totals))
if(totals.missing+totals.silent)process.exitCode=1
