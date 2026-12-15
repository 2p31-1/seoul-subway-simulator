import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import * as T from 'three'
import {mix,smoothstep} from '../lines.ts'
import {cheongdamRoofEnd} from './bridges.ts'
import {canvasMap} from './materials.ts'

// OSM 1042090896. The six lanes swing west by Jayang station and east
// before the subway enters the south portal. Keep the road centre lines
// from seoul-streets, including their actual curves and traffic.
export function cheongdamRoad(c:Course,row:number[],x:number,z:number,ground:number){
  if(c.line.code!=='K7'||!row[5]||!row[8]||row[6]!==3||row[4]!==10)return
  if(x<7350||x>7910||z<3650||z>5220)return
  const water=c.track.water?.[0]
  if(!water)return
  const north=c.dir===1?water[0]:water[1]
  const d=north+c.dir*(z-c.frame(north).z)/.94
  // Use an estimated vertical separation above the actual rail profile.
  // Blend the approaches back into the DEM outside the shared structure.
  const level=c.frame(d).y+8.85
  const blend=z<3950?smoothstep(7350,7750,x):1-smoothstep(4780,5220,z)
  return mix(ground,level,blend)
}

// The rail viaduct is shorter than the 1,211 m road bridge. Approximate
// the 660 m main section with eight spans, longest 90 m, and use shorter
// approach spans on the banks. All distances run south from Jayang.
const main=[160,235,325,410,490,570,655,745,820]
const middle=1.93
function screen(b:Batch){
  const key='Cheongdam wire mesh'
  if(b.kit.has(key))return key
  const size=64,rgba=new Uint8Array(size*size*4).fill(255)
  for(let i=0;i<size;i++)for(let j=0;j<size;j++){
    rgba[(i*size+j)*4+3]=((i+j)%32<2||(i-j+size)%32<2)?188:0
  }
  const map=b.kit.keep(new T.DataTexture(rgba,size,size))
  map.wrapS=map.wrapT=T.RepeatWrapping
  map.magFilter=T.LinearFilter
  map.minFilter=T.LinearMipmapLinearFilter
  map.generateMipmaps=true
  map.needsUpdate=true
  return b.kit.set(key,new T.MeshStandardMaterial({map,transparent:true,depthWrite:false,roughness:.83}))
}

// Jabeolle in Ttukseom Hangang Park. The centreline follows the middle
// of OSM footprint 275617366. Roof radii, windows and Y supports are
// estimates from the carriage view in UM_g4s36ukA, 16–28 s.
const gallery=new T.CatmullRomCurve3([
  [7799,3846],[7787,3880],[7764,3942],[7750,3980],[7741,3994],
  [7721,4003],[7705,3999],[7691,3984],[7690,3967],[7695,3952]
].map(([x,z])=>new T.Vector3(x,0,z)))
function section(t:number){
  const p=gallery.getPointAt(t),v=gallery.getTangentAt(t)
  const wide=smoothstep(.4,.76,t),cap=Math.sqrt(Math.max(0,1-Math.max(0,(t-.969)/.031,1-t/.018)**2))
  p.y=24.3-2.1*t
  return {p,normal:new T.Vector3(v.z,0,-v.x),w:(4.4+5.1*wide)*cap,h:(3.6+3.72*wide)*cap}
}
let shell:T.BufferGeometry|undefined
function jabeolle(b:Batch){
  const key='Ttukseom gallery'
  if(!b.kit.has(key)){
    const map=b.kit.keep(canvasMap(2048,384,(ctx,w,h)=>{
      ctx.fillStyle='#c4c5c1';ctx.fillRect(0,0,w,h)
      ctx.fillStyle='#9b9f9e'
      for(let y=0;y<h;y+=5)ctx.fillRect(0,y,w,1)
      for(let x=0;x<w;x+=64)ctx.fillRect(x,0,1,h)
      for(const y of [h*.25,h*.75])for(let x=99;x<w-65;x+=x<1170?114:164){
        const r=14+25*smoothstep(780,1520,x)
        ctx.save()
        ctx.beginPath();ctx.ellipse(x,y,r*1.68,r,0,0,2*Math.PI)
        ctx.strokeStyle='#f2f0e7';ctx.lineWidth=5;ctx.stroke();ctx.clip()
        ctx.fillStyle='#35525b';ctx.fillRect(x-80,y-42,160,84)
        ctx.fillStyle='#677e83';ctx.fillRect(x-80,y-40,160,30)
        ctx.fillStyle='#202d33'
        for(let u=x-70;u<x+80;u+=14)ctx.fillRect(u,y-42,1.5,84)
        ctx.fillRect(x-80,y-10,160,2)
        ctx.restore()
      }
    }))
    b.kit.set(key,new T.MeshStandardMaterial({map,roughness:.57,metalness:.24}))
  }
  if(!shell){
    const points:number[]=[],uv:number[]=[],index:number[]=[]
    for(let i=0;i<=96;i++){
      const t=i/96,{p,normal,w,h}=section(t)
      for(let j=0;j<=24;j++){
        const a=j*Math.PI/12,x=w*Math.sin(a),k=points.length/3
        points.push(p.x+x*normal.x,p.y+h*Math.cos(a),p.z+x*normal.z)
        uv.push(t,j/24)
        if(i&&j)index.push(k-26,k-25,k,k-26,k,k-1)
      }
    }
    shell=new T.BufferGeometry()
    shell.setAttribute('position',new T.Float32BufferAttribute(points,3))
    shell.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
    shell.setIndex(index);shell.computeVertexNormals()
  }
  b.add(shell,key,new T.Matrix4(),0xffffff)
  for(let i=0;i<11;i++){
    const {p,normal,w,h}=section((i+.5)/11)
    const foot=new T.Vector3(p.x,p.y-h-2.14,p.z)
    b.rod('cement',new T.Vector3(p.x,5,p.z),foot,.83,0xbdbab1)
    for(const s of [-1,1]){
      const top=p.clone().addScaledVector(normal,w*s*.57)
      top.y-=h*.77
      b.rod('paint',foot,top,.44,0xd7dbd8)
    }
  }
}

export function cheongdamBridge(b:Batch,start:number,end:number){
  const c=b.course,north=c.dir===1?start:end,length=end-start
  const at=(m:number)=>north+c.dir*m
  const roof=cheongdamRoofEnd(c,{a:start,b:end})
  const covered=Math.abs(roof-north),lo=Math.min(north,roof),hi=Math.max(north,roof)
  const mesh=screen(b)
  jabeolle(b)
  // A shallow soffit supports the 6.87 m rigid contact-rail fixings.
  // The curved upper carriageways themselves belong to the road tiles.
  b.sweep('paint',lo,hi,[[-5.6,7.21],[-5.6,6.84],[5.6,6.84],[5.6,7.21]],0x6c7470,2,3,()=>middle)
  // The OSM road midpoint lies 3.7–5.2 m west of the rail pair. Keep
  // the structural plate even when street fixtures and cars are hidden.
  const centre=(m:number)=>middle-c.dir*(3.7+1.5*smoothstep(300,800,m))
  const from=at(100),to=at(850)
  b.sweep('paint',Math.min(from,to),Math.max(from,to),
    [[-11.7,7.42],[-11.7,7],[11.7,7],[11.7,7.42]],0x5d706c,2,3,d=>centre(Math.abs(d-north)))
  for(const side of [-1,1]){
    const wall=middle+side*4.54
    const beam=middle+side*4.95
    b.sweep('paint',start,end,[[-.23,-1.94],[-.23,-.29],[.23,-.29],[.23,-1.94]],0x617671,2,2,()=>wall)
    b.sweep('steel',start,end,[[-.35,-2],[-.35,-1.88],[.35,-1.88],[.35,-2]],0x6b7975,2,2,()=>wall)
    b.sweep('paint',lo,hi,[[-.38,6.87],[-.38,6.1],[.38,6.1],[.38,6.87]],0x505e5f,2,3,()=>beam)
    b.sweep('steel',lo,hi,[[-.62,6.14],[-.62,5.88],[.62,5.88],[.62,6.14]],0x727f79,2,3,()=>beam)
    // Short mesh panels leave the river visible from the passenger seats.
    // See UM_g4s36ukA at 4–12 s. Existing cable trays are in way.ts.
    b.sweep(mesh,start,end,[[0,.61],[0,1.36]],0x464b47,.2,2,()=>wall)
    b.sweep('steel',start,end,[[-.032,1.33],[-.032,1.4],[.032,1.4],[.032,1.33]],0x5f6662,1,2,()=>wall)
    for(let m=0;m<length;m+=2.56)b.box('steel',at(m),wall,.99,.081,.83,.094,0x454f4b)
  }
  const stations=[0,40,80,120,...main,862,covered,(covered+length)/2,length]
  for(const [i,m] of stations.entries()){
    const d=at(m),base=5.7-b.frame(d).y
    const river=m>=main[0]&&m<=main[main.length-1]
    const w=river?12.8:11.5
    b.box('cement',d,middle,-2.56,w,1.32,4.1,0xaaa497)
    if(river){
      b.box('column',d,middle,(base-2.42)/2,11.2,-base-3.42,3.47,0xaca795)
      b.box('cement',d,middle,base-.2,12.5,2.6,4.86,0x737069)
      b.box('cement',d,middle,base,12.6,.68,4.94,0x534f45)
    }else{
      for(const s of [-1,1])b.pole('column',d,middle+s*3,(base-3)/2,1.14,-base-3,0xa5a196)
    }
    if(m>covered)continue
    // The channel piers split into splayed V legs. Use straight supports
    // at the park and portal, where the upper deck leaves the railway.
    for(const s of [-1,1]){
      const foot=middle+s*5.48
      b.box('cement',d,foot,-.52,1.54,3.1,3.39,0x928e83)
      if(river){
        for(const sign of [-1,1]){
          const top=at(m+sign*8.2)
          b.rod('paint',b.coord(d,foot,.21),b.coord(top,foot,6.48),.72,0x838f8a,1.38)
          b.box('steel',top,foot,6.61,1.74,.72,2.07,0x596865)
          b.box('dim',d+sign*1.38,foot,.94,.67,.08,.22,0xf6d6a5)
        }
      }else b.box('column',d,foot,3.56,1.17,6.91,1.57,0xa7a59e)
    }
    if(i===0)continue
    const previous=stations[i-1],count=Math.round((m-previous)/5.4)
    for(let j=1;j<=count;j++){
      const n=mix(previous,m,j/count),p=at(n)
      const wide=n>100&&n<850
      const width=wide?22.4:12
      const x=wide?centre(n):middle
      b.box('paint',p,x,6.58,width,.92,.33,0x566560)
      b.box('steel',p,x,6.08,width,.098,.59,0x627471)
    }
    if(river&&previous>=main[0]){
      const mid=at((previous+m)/2)
      for(const s of [-1,1]){
        const x=middle+s*5.16
        b.box('paint',mid,x,2.74,.49,7.88,.69,0x63746f)
        for(const y of [-.74,6.27])b.box('steel',mid,x,y,.81,.82,1.28,0x445651)
      }
      b.box('paint',mid,middle,-1.37,11,.91,.83,0x596a67)
    }
  }
  // Only the last few metres are cut into the bank. Keep daylight over
  // the curved approach where the road has already turned east.
  for(const side of [-1,1]){
    const portal=at(length),tip=at(length-37)
    const shift=(d:number)=>middle+side*(4.93+Math.abs(d-portal)*.024)
    b.sweep('cement',Math.min(tip,portal),Math.max(tip,portal),
      [[-.19,-2.4],[-.19,.06],[.19,.06],[.19,-2.4]],0x908b81,2.5,1.5,shift)
    for(let n=0;n<18;n++){
      const d=at(length-1-2*n),h=1.16+5.28*smoothstep(0,17,17-n)
      b.box('cement',d,shift(d),h/2-.34,.42,h,2.09,0x938f85)
    }
  }
  return b.finish()
}
