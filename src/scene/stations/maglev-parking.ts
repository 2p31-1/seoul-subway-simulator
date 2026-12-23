import {MeshStandardMaterial,RepeatWrapping} from 'three'
import {canvasMap} from '../materials.ts'
import {random} from '../geometry.ts'
import {across,along,type Shed} from './arex-parts.ts'
import {ground,mass,spot} from './arex-hall-parts.ts'

// The long-term car parks of Terminal 1 lie on both sides of the guideway
// before and after stop 102 (OSM 233543912, 279346989, 279346991/2). The
// mapped aisles run along the track every 17.5 m. The parked cars, lamps
// and colours are estimates from the photos at kric.go.kr.
const bay=2.5,cars=8
const paints=['#e9eaea','#2b2d31','#c9ccd0','#f1f1ee','#6d7278','#3d434c','#dcdddb','#7d2a2c']
const shades=[0xe9eaea,0x2b2d31,0xc9ccd0,0xf1f1ee,0x6d7278,0x3d434c,0xdcdddb,0x7d2a2c]
const long=6.6
function finishes(s:Shed){
  const {kit}=s.b
  if(kit.has('parked cars'))return true
  if(typeof document==='undefined')return false
  // Eight cars seen from above, nose to tail across the strip.
  const top=kit.keep(canvasMap(512,512,(p,w,h)=>{
    p.clearRect(0,0,w,h)
    const m=w/(bay*cars)
    for(let i=0;i<cars;i++){
      const v=h-(i+.5)*bay*m,half=.92*m
      const band=(a:number,b:number,color:string,inset=0)=>{p.fillStyle=color;p.fillRect(a*m,v-half+inset*m,(b-a)*m,2*half-2*inset*m)}
      band(0,long,paints[i])
      for(const [a,b] of [[2.05,2.75],[4.55,5.2]])band(a,b,'#20262b',.13)
      for(const a of [0,long-.55]){band(a,a+.55,'#2a2c2e',.05);band(a+.1,a+.42,paints[i],.32)}
    }
  }))
  const side=kit.keep(canvasMap(256,256,(p,w,h)=>{
    p.clearRect(0,0,w,h)
    const m=w/4.6,y=(v:number)=>h-v*m
    const shape=(color:string,points:[number,number][])=>{
      p.fillStyle=color;p.beginPath()
      points.forEach(([u,v],i)=>i?p.lineTo(u*m,y(v)):p.moveTo(u*m,y(v)))
      p.closePath();p.fill()
    }
    shape('#ffffff',[[0,.28],[0,.82],[.95,.95],[1.6,1.44],[3.35,1.44],[4.1,.98],[4.6,.9],[4.6,.28]])
    shape('#262c31',[[1.2,.95],[1.7,1.36],[3.25,1.36],[3.85,.97]])
    p.fillStyle='#1b1c1e'
    for(const u of [.85,3.72]){p.beginPath();p.arc(u*m,y(.33),.33*m,0,2*Math.PI);p.fill()}
  }))
  for(const [key,map] of [['parked cars',top],['parked sides',side]] as const){
    map.wrapS=map.wrapT=RepeatWrapping
    kit.set(key,new MeshStandardMaterial({map,alphaTest:.5,roughness:.35,metalness:.15}))
  }
  return true
}

export function maglevParking(s:Shed){
  const {b}=s,rng=random(1605),dressed=finishes(s)
  for(const [from,to] of [[-226,-66],[-15,92]])for(const k of [-1,1]){
    const [a,z]=[along(s,from),along(s,to)].sort((p,q)=>p-q)
    const near=k<0?-27:29,far=k*200
    // The mapped lots are level. Lift each one clear of the 32 m terrain
    // mesh and close its rim down to the ground.
    let level=-Infinity
    for(let i=0;i<=6;i++)for(let j=0;j<=10;j++)
      level=Math.max(level,ground(s,from-4+(to-from+8)*i/6,near+(far-near)*j/10))
    level+=.06
    const strip=(q:number,u:number,y:number,color:number)=>{
      const [l,r]=[across(s,q),across(s,u)].sort((p,q)=>p-q)
      b.sweep('cement',a-4,z+4,[[l,y],[r,y]],color,4,24)
    }
    strip(near,far,level,0x56595c)
    for(const q of [near,far]){
      // A grassed bank, one and a half across to one down.
      const out=(q===near?-k:k)*4.8
      b.sweep('cement',a-4,z+4,[[across(s,q+out),level-3.2],[across(s,q),level]],0x7c8262,3,8)
    }
    for(const t of [from-4,to+4]){
      const p=(q:number,y:number)=>spot(s,[t,q,y])
      const foot=(q:number)=>spot(s,[t+(t<from?-4.8:4.8),q,level-3.2])
      b.quad('cement',foot(near-k*4.8),foot(far+k*4.8),p(far,level),p(near,level),0x7c8262,3)
    }
    // Planted kerb along the guideway side.
    strip(near,near+k*1.6,level+.12,0x6f7a52)
    for(let i=0;i<9;i++){
      const aisle=k*(49.5+17.5*i)
      for(const o of [-1,1]){
        const middle=aisle+o*5.7
        if(Math.abs(middle)>232)continue
        if(!dressed)continue
        // The strip follows bonnet, screen, roof and boot.
        const origin=Math.floor(rng()*cars)*bay
        const profile:[number,number][]=[[-2.3,.3],[-2.28,.85],[-1.35,.98],[-.7,1.45],[1.05,1.45],[1.8,.98],[2.28,.9],[2.3,.3]]
        const line=profile.map(([u,y])=>[across(s,middle+u),level+y] as [number,number])
        b.sweep('parked cars',a,z,line,0xffffff,bay*cars,24,undefined,undefined,false,undefined,origin)
        // One flank per car. The strip itself is hollow.
        const start=Math.ceil((a-origin)/bay),end=Math.floor((z-origin)/bay)
        for(let n=start;n<end;n++){
          const d=origin+(n+.5)*bay-.92,t=(d-s.st.d)*b.course.dir
          const color=shades[((n%cars)+cars)%cars]
          b.quad('parked sides',spot(s,[t,middle-2.3,level]),spot(s,[t,middle+2.3,level]),
            spot(s,[t,middle+2.3,level+1.5]),spot(s,[t,middle-2.3,level+1.5]),color,4.6)
        }
      }
      if(i%2)continue
      for(let t=from+18;t<to;t+=42){
        mass(s,'paint',t,aisle+k*8.75,level+4.5,.14,9,.14,0xb9bdc0)
        mass(s,'paint',t,aisle+k*8.75,level+9,2.6,.1,.3,0xb9bdc0)
      }
    }
  }
}
