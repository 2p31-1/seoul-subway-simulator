import {platformDetails} from './platform-details.ts'
import {stationSurvey} from './station-survey.ts'
import {BoxGeometry,CylinderGeometry,DataTexture,LinearFilter,LinearMipmapLinearFilter,MeshStandardMaterial,Object3D,RepeatWrapping,SRGBColorSpace} from 'three'
import type {Course,Platform} from '../course.ts'
import {apronHoles,underpassEnd,underpassSteps} from './platform-access.ts'
import {smoothstep} from '../lines.ts'
import {HALF,PI,tint,type Batch,type ProfilePoint} from './geometry.ts'
import type {signs} from './signs.ts'
import type {Apron} from './openStation.ts'
import {supports,suspension} from './catenary.ts'
import {vergeLand} from './verge.ts'
import {waitingBooth} from './stations/line-sheds.ts'
import {wallLocker,wallLockers} from './stations/line34-props.ts'
import {oksuRooms,oksuTaken} from './stations/oksu-rooms.ts'

type Labels=ReturnType<typeof signs>
type Bench=(d:number,x:number,side:number)=>void
type Point=[number,number]
const orange=0xca642e,red=0xa53a2b,green=0x659147,ivory=0xe4e1d8
const metal=0x929b9d,pale=0xdfe2e2,dark=0x3c4b51,smoke=0x587278,blue=0x426979
const sides=[-1,1]

// Small ceramic tiles on 335 and pierced, riveted webs on K114.
// KRIC station photo essay 4099 (2026), frames 113, 114, 119, 121, 124.
// Keep one map per surface kit. No downloaded imagery in the renderer.
function finishes(b:Batch,metro:boolean){
  const kit=b.kit
  if(!kit.has('oksu-polycarbonate')){
    kit.set('oksu-polycarbonate',new MeshStandardMaterial({
      roughness:.42,metalness:.04,transparent:true,depthWrite:false,opacity:.71
    }))
  }
  // The rounded aisle vaults of 335 pass light but no view.
  if(metro&&!kit.has('oksu-milk'))kit.set('oksu-milk',new MeshStandardMaterial({
    roughness:.55,metalness:.02,transparent:true,depthWrite:false,opacity:.95
  }))
  const key=metro?'oksu-mosaic':'oksu-web'
  if(kit.has(key))return
  const w=256,h=metro?256:48,data=new Uint8Array(w*h*4)
  const palette=[0x324e72,0x3277ad,0x54a6bc,0xb3bc75,0x5081aa,0xdb6337,0xf3d48a,0x293b5e,
    0x37495c,0x9ca86d,0xca4b39,0xf6d15d,0x305080,0x1094a4,0xb9cbad,0x448c7f]
  for(let y=0;y<h;y++)for(let x=0;x<w;x++){
    const i=(y*w+x)*4
    const grain=((x*129+y*31+x*y*23)%37)/37
    const grout=x%16<1||y%16<1
    const tile=(x>>4)*7+(y>>4)*13
    const tone=metro?(grout?0xc8c7b7:palette[((x>>4)+(tile%23===0?1:0))%16]):0xffffff
    const shade=metro?.84+grain*.06+(tile%11)*.01:.79+grain*.17
    for(let n=0;n<3;n++)data[i+n]=Math.min(255,((tone>>(16-8*n))&255)*shade)
    data[i+3]=!metro&&Math.hypot(x%64-32,y-24)<11?0:255
  }
  const map=kit.keep(new DataTexture(data,w,h))
  map.colorSpace=SRGBColorSpace
  map.generateMipmaps=true
  map.minFilter=LinearMipmapLinearFilter
  map.magFilter=LinearFilter
  map.wrapS=map.wrapT=RepeatWrapping
  map.anisotropy=4
  map.needsUpdate=true
  kit.set(key,new MeshStandardMaterial({map,roughness:metro?.42:.68,metalness:metro?.08:.27,alphaTest:metro?0:.4}))
}

// OSM 1204649561 (335) and 407871381 (K114). In the 2020 transfer walk
// 4KhuCJnTf4k the green ribs and the red mezzanine are visible at 0:16,
// the enclosed passage at 1:07 and the orange upper platform at 3:03.
// Heights above the rail, roof sections and member sizes are estimates.
export function oksuStation(b:Batch,st:Platform,aprons:Apron[],labels:Labels,f:number,gap:number,bench:Bench){
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const metro=st.stop.code==='335'
  finishes(b,metro)
  const a=st.d-st.half,z=st.d+st.half,mid=gap/2
  const out=mid-aprons[0].left
  const paint=metro?orange:survey.beam??green
  const shoulder=metro?5.26:3.8
  const width=metro?out-2.15:out
  const rise=metro?5.01:4.55
  const ridge=rise+shoulder
  const deck=metro?-1.45:-1.73
  const slab:ProfilePoint[]=[[mid-out,deck],[mid-out,-.39],[mid+out,-.39],[mid+out,deck],[mid-out,deck]]
  if(metro){
    // Keep the openings of the steps clear through the slab.
    b.sweep('cement',a,st.d-7,slab,0x888780,2)
    b.sweep('cement',st.d+7,z,slab,0x888780,2)
    let from=mid-out
    for(const [l,r] of [...apronHoles(aprons),[mid+out,mid+out]]){
      b.sweep('cement',st.d-7,st.d+7,[[from,deck],[from,-.39],[l,-.39],[l,deck],[from,deck]],0x888780,2)
      from=r
    }
  }else b.sweep('cement',a,z,slab,0x888780,2)
  const bays=metro?60:44
  const arc=(i:number,shrink=0):Point=>{
    const r=i*PI/16
    return [mid+(width-shrink)*Math.cos(r),shoulder+(rise-shrink)*Math.sin(r)]
  }
  // Leave the middle of the lower roof open for the upper ticket hall.
  const sections=metro?[[a,z]]:[[a,st.d-20],[st.d+20,z]]
  for(const [lo,hi] of sections){
    const shell:ProfilePoint[]=[]
    for(let i=0;i<=16;i++)shell.push(arc(i))
    for(let i=0;i<16;i++){
      const skylight=metro?(i===7||i===8):i===6||i===9
      const clear=metro||i<4||i>=12
      b.sweep(skylight?'glass':clear?'oksu-polycarbonate':'base',lo,hi,[shell[i],shell[i+1]],
        skylight?0xc7e8de:metro?0xbfcfd2:clear?0xaddec0:0x939e97)
    }
    for(let i=1;i<16;i+=2){
      const [x,y]=arc(i,.066)
      b.sweep('steel',lo,hi,[[x-.052,y+.062],[x-.052,y-.06],[x+.052,y-.06],[x+.052,y+.062]],metro?0x755147:paint)
    }
    b.sweep('paint',lo,hi,[[mid-.085,ridge-.1],[mid-.08,ridge+.08],[mid+.08,ridge+.08],[mid+.085,ridge-.1]],metal)
  }
  const step=(z-a)/bays
  for(let j=0;j<=bays;j++){
    const d=a+j*step
    if(!metro&&Math.abs(d-st.d)<19.9)continue
    const end=!j||j===bays
    const truss=metro&&(end||j%3===0)
    for(let i=0;i<16;i++){
      const p=b.coord(d,...arc(i)),q=b.coord(d,...arc(i+1))
      b.rod('paint',p,q,end?.152:.073,paint,.14)
      if(!metro){
        const [x0,y0]=arc(i,.19),[x1,y1]=arc(i+1,.19)
        b.box('oksu-web',d,(x0+x1)/2,(y0+y1)/2,Math.hypot(x1-x0,y1-y0)+.033,.394,.105,
          paint,0,0,Math.atan2(y1-y0,x1-x0))
        b.rod('paint',b.coord(d,...arc(i,.394)),b.coord(d,...arc(i+1,.394)),.044,paint,.19)
      }
      if(truss){
        const inner=b.coord(d,...arc(i,.49))
        const next=b.coord(d,...arc(i+1,.49))
        b.rod('paint',inner,next,.061,orange,.09)
        // Alternate diagonals between the chords and close both springings.
        b.rod('paint',i%2?inner:next,i%2?q:p,.038,orange,.061)
        if(i===0)b.rod('paint',inner,p,.061,orange,.09)
        if(i===15)b.rod('paint',next,q,.061,orange,.09)
      }
    }
  }
  for(const {left,right,fence:s} of aprons){
    const wall=s<0?left:right,edge=s<0?right:left
    // The near and far faces swap when the driver reverses direction.
    const detail=platformDetails(b.course.line.code,st.stop.code,-s*b.course.dir)
    const baseHeight=detail.baseHeight??.28
    const column=mid+s*width
    const sideRoof=metro?shoulder:5.52
    const pillar=metro?column:wall-s*1.23
    const sil=metro?f+1.09:f+.63
    const base=metro?0xddc397:0xbecabe
    // Springing of the glazing above the window band. On 335 the band is two
    // rows of small panes, about .9 m tall against the 1.09 m tile wall.
    const eaves=metro?sil+.92:shoulder
    // The concrete apron already ends at wall. Project the tile cladding
    // beyond it and wrap the soffit, keeping paint off the tile plane.
    const fascia=wall+s*.061
    b.sweep('tile',a,z,[[wall,-.41],[fascia,-.41],[fascia,sil],[wall-s*.13,sil],[wall-s*.13,f]],base,1.34)
    b.sweep('paint',a,z,[[fascia+s*.019,f+.1],[fascia+s*.019,sil-.06]],metro?orange:green)
    if(metro){
      const x=wall-s*.149
      if(s===b.course.dir){
        // Geumho-bound window in the April 2022 view. The multicolour
        // mosaic in the KRIC photographs is on the Apgujeong side.
        for(let i=0;i<10;i++){
          const y=f+1.09*i/10
          const color=i===0?0x302e2a:i%4===0?0xac7658:survey.tile??0xd9c7a9
          b.sweep('tile',a,z,[[x,y],[x,y+.109]],color,1.09)
        }
      }else b.sweep('oksu-mosaic',a,z,[[x,f],[x,sil]],0xffffff,1.09)
    }
    b.sweep(!metro&&s===-b.course.dir?'oksu-polycarbonate':'glass',a,z,
      [[wall,sil],[wall,eaves]],metro?0xc4d3d6:0x9ed5b5)
    if(!metro)for(const h of [sil,sil+.91]){
      b.sweep('base',a,z,[[wall-s*.155,h],[wall-s*.155,h+.063],[wall,h+.063]],metal)
    }
    if(metro){
      // Line 3 has a high central barrel and two much lower rounded
      // shoulders. The tiled side parapets are visible from Dongho-ro.
      const x=wall-s*.075
      for(const [low,high] of [[0,.09],[.39,.54],[.83,.92]])
        b.sweep('paint',a,z,[[wall,sil+low],[x,sil+low],[x,sil+high],[wall,sil+high]],pale)
      b.sweep('base',a,z,[[wall-s*.17,sil-.03],[wall-s*.17,sil+.02],[wall,sil+.02]],pale)
      const hood:Point[]=[[wall,eaves]]
      for(let i=1;i<=6;i++){
        const u=i*HALF/6
        hood.push([wall-s*2.15*(1-Math.cos(u)),shoulder-(shoulder-eaves)*(1-Math.sin(u))])
      }
      // Daylight comes through the milky hood. A plain white would turn
      // grey on its shaded inner face.
      b.sweep('oksu-milk',a,z,hood,tint(0xf7f6ed,2.1))
      // One pale rib to every window, three to a bay of the main trusses.
      for(let j=0;j<=bays*3;j++){
        const d=a+j*step/3
        for(let i=1;i<hood.length;i++)b.rod('paint',b.coord(d,...hood[i-1]),b.coord(d,...hood[i]),.035,pale,.07)
        b.box('paint',d,wall-s*.045,sil+.46,.09,.92,.2,pale)
      }
    }
    const inner=edge+s*.29
    // Open joists, with the lower central stair bay left unobstructed.
    for(const [lo,hi] of sections){
      const height=sideRoof-.47
      const chord=(u:number)=>{
        b.sweep('paint',lo,hi,[[u-.068,height],[u-.068,sideRoof],[u+.068,sideRoof],[u+.068,height],[u-.068,height]],paint)
      }
      if(!metro){
        chord(inner);chord(pillar);chord((inner+pillar)/2)
      }
      else b.sweep('grime',lo,hi,[[inner,sideRoof],[pillar,sideRoof]],survey.ceiling??0x51555a)
    }
    for(let j=0;j<=bays;j++){
      const d=a+j*step,near=Math.abs(d-st.d)
      if(!metro)b.box('steel',d,wall,(shoulder+sil)/2,.096,shoulder-sil,.11,green)
      const post=metro?j%3===0:j%2===0
      if(post&&(metro?near>8:near>19.9)){
        b.pole('paint',d,pillar,(sideRoof+f)/2,metro?.212:.149,sideRoof-f,detail.postColor??paint)
        b.pole('base',d,pillar,f+baseHeight/2,metro?.224:.162,baseHeight,detail.base??dark)
        if(!metro&&detail.band!==undefined)b.pole('paint',d,pillar,f+1.36,.152,.134,detail.band)
        const trussWidth=Math.abs(pillar-inner)
        b.box(metro?'paint':'oksu-web',d,(inner+pillar)/2,sideRoof-.34,trussWidth+.24,.38,.14,paint)
        if(metro){
          for(const k of sides){
            const q=(inner+pillar)/2
            b.rod('paint',b.coord(d,q,sideRoof-.61),b.coord(d,q+k*trussWidth/2,sideRoof),.049,orange)
          }
        }
        if(!metro&&j%4===2&&j<bays){
          const q=pillar-s*.18
          b.box('steel',d,q,f+1.81,.077,2.24,.51,metal)
          b.face(labels.pole,d,q-s*.041,f+2.14,.446,1.58,-s*HALF)
          if(labels.yongsanTransfer)b.face(labels.yongsanTransfer,d,q-s*.041,f+.99,.446,.678,-s*HALF)
        }
        if(metro&&j>0&&j<bays&&j%9===0){
          b.box('paint',d,pillar-s*.206,f+1.76,.059,.87,.43,dark)
          b.face(labels.pole,d,pillar-s*.238,f+1.76,.39,.82,-s*HALF)
        }
      }
      if(j===bays)continue
      const m=d+step/2
      const light=edge+s*1.01
      if(metro){
        // Exposed orange pipe truss, metal cable runs and pendant
        // luminaires under the opaque strip. KRIC photos 111–115.
        for(const x of [inner,pillar]){
          b.pipe('paint',d,d+step,x,sideRoof-.55,.087,orange)
          b.pipe('paint',d,d+step,x,sideRoof-.049,.057,orange)
          for(let k=0;k<3;k++){
            const t=d+k*step/3,rising=(j+k)%2
            b.rod('paint',b.coord(t,x,sideRoof-(rising?.55:.049)),
              b.coord(t+step/3,x,sideRoof-(rising?.049:.55)),.032,orange)
          }
        }
        for(let k=0;k<5;k++)b.pipe('steel',d,d+step,pillar-s*(.25+k*.096),
          sideRoof-.21,.038,k%2?dark:metal)
        b.box('steel',m,light,sideRoof-.29,1.28,.041,.07,metal)
        if(j%2===0){
          b.pole('steel',m,light,sideRoof-.44,.059,.34,dark)
          b.pole('steel',m,light,sideRoof-.59,.254,.122,metal)
          b.pole('strip',m,light,sideRoof-.666,.209,.046,0xfffaea)
        }
      }else{
        for(const k of sides)b.box('steel',m+k*1.03,light,6.25,.041,2.44,.048,metal)
        if(near>=20)b.box('oksu-web',d,(inner+pillar)/2,sideRoof-.26,Math.abs(pillar-inner),.41,.096,paint)
        b.box('base',m,light,sideRoof-.61,.225,.147,step-.08,dark)
        b.box('strip',m,light,sideRoof-.69,.135,.042,step-.42,0xf5f7eb)
      }
      if(Math.abs(m-st.d)<(metro?12:21)||metro&&Math.abs(m-st.d-b.course.dir*42)<5.5)continue
      const bay=b.course.dir>0?j:bays-1-j
      if(metro&&bay===8){waitingBooth(b,m,wall-s*.3,s,f,[0xb4b7b9,0x4b47a4]);continue}
      if(!metro&&oksuTaken((m-st.d)*b.course.dir))continue
      if(bay%6===2){
        const x=wall-s*.69
        if(metro&&detail.bench!==undefined){
          // Coloured shells at the Geumho-bound window. The green pair
          // separates the red and blue seats in the platform photograph.
          const colors=[0x315b95,0x315b95,detail.bench,detail.bench,0xb03632,0xb03632]
          b.box('steel',m,x,f+.363,.192,.091,2.89,metal)
          for(const k of [-1.16,0,1.16])b.box('steel',m+k,x,f+.174,.21,.348,.064,metal)
          colors.forEach((color,i)=>{
            const d=m+b.course.dir*(i-2.5)*.48
            b.box('paint',d,x,f+.438,.434,.063,.448,color)
            b.box('paint',d,x+s*.21,f+.641,.068,.438,.448,color,0,0,-s*.14)
          })
        }else bench(m,x,s)
      }
      if(metro&&bay===21)wallLocker(b,m,wall-s*.44,s,f,wallLockers['K3/335'])
      if(metro&&j%6===4){
        const x=wall-s*.2
        b.box('paint',m,x,f+1.64,.058,.088,5.18,orange)
        b.face(labels.nameFor(s!==st.side),m,x-s*.043,f+1.64,4.86,.81,-s*HALF)
      }
      if(j%7===1){
        const x=(wall+edge)*.5
        const key=j%2===0&&s===st.side?labels.led:s===st.side?labels.platform:labels.farPlatform??labels.platform
        // The board marks the side of the train, so its faces are a pair.
        const pair=key===labels.led?undefined:s===st.side?labels.hubs?.near:labels.hubs?.far,left=s*b.course.layoutSign(m)>0?0:1
        panel(b,m,x,f+2.77,sideRoof-.1,2.25,key===labels.led?2.25*360/1280:.45,key,pair&&[pair[left],pair[1-left]])
      }
    }
    for(const d of [a,z]){
      const x=(left+right)/2,w=right-left
      b.box('cement',d,x,(f-.44)/2,w,f+.44,.15,0x8d8f8a)
      b.box('glass',d,x,(f+shoulder)*.5,w,shoulder-f,.083,0x86acb5)
      b.box('paint',d,x,shoulder-.14,w,.27,.21,paint)
      for(let i=0;i<=4;i++)b.box('steel',d,left+.06+(w-.12)*i/4,(shoulder+f)/2,.092,shoulder-f,.12,metal)
      for(const h of [f+.56,f+1.15])b.box('steel',d,x,h,w,.053,.084,metal)
    }
    if(metro){
      downstairs(b,st,(left+right)/2,f,labels)
      waitingRoom(b,st,wall,s,f,labels)
    }else{
      const stair=wall-s*2.42
      upstairs(b,st,stair,f,labels)
      oksuRooms(b,st,wall,s,f)
      if(s===-b.course.dir&&labels.office){
        const q=stair-s*1.56
        b.box('base',st.d,stair,f+1.7,3.08,3.4,19.3,ivory)
        b.box('paint',st.d,q,f+2.41,.082,.12,19.3,orange)
        b.box('steel',st.d,q,f+1.17,.097,2.32,1.33,metal)
        b.box('paint',st.d,q-s*.064,f+1.27,.06,1.98,1.17,blue)
        for(const k of sides){
          b.box('light',st.d+3.48*k,q-s*.061,f+1.67,.08,1.04,2.56,0x9ba3a0)
          for(let j=-1;j<=1;j++)b.box('paint',st.d+3.48*k+j*.837,q-s*.11,f+1.68,.046,.94,.787,ivory)
        }
        panel(b,st.d,q-s*.72,f+2.79,5.51,1.31,.327,labels.office)
      }
    }
  }
  // No independent portal penetrates the shed. Hang the registers off a
  // portal beam attached to each roof, on the player's existing span grid.
  supports(a,z,d=>{
    const top=6.55
    const x=gap/2
    b.box('steel',d,x,top,gap+4.32,.14,.216,metal)
    for(const s of sides){
      const hanger=metro?9.72:Math.abs(d-st.d)<5.1?7.38:Math.abs(d-st.d)<20?11.14:8.28
      b.box('steel',d,x+s*2.78,(top+hanger)/2,.109,hanger-top,.137,metal)
      suspension(b,d,x+s*x,s,top)
    }
  })
  if(!metro)lowerHall(b,st,mid,out)
  for(let j=0;j<(metro?10:11);j++){
    let d=a+(j+.5)*(z-a)/(metro?10:11)
    // Leave a full span across the 14 m road under the station (519099452).
    if(metro&&Math.abs((d-st.d)*b.course.dir-31.5)<1)d+=12*b.course.dir
    const baseY=metro?-5.65:deck
    // Bury both footing corners below the lowest flood terrace (7.5 m),
    // as on the lower-detail crossing seen from the other line.
    const foot=7-b.course.frame(d).y
    b.box('cement',d,mid,baseY-.32,2*out,.66,1.8,0x8c8b81)
    for(const s of sides){
      // Keep the entrance side open at the shopfront; the orange
      // centre post is visible beside the sign in KRIC photo 105.
      const entry=metro&&Math.abs((d-st.d)*b.course.dir+10.5)<1&&s===-b.course.dir
      const x=mid+(entry?1.34*b.course.dir:s*out*.72)
      b.box('column',d,x,(baseY+foot)/2,1.44,baseY-foot,1.43,entry?orange:0xb7b5a9)
    }
  }
  upperHall(b,labels)
  interchange(b)
  otherLine(b,!metro)
}

function panel(b:Batch,d:number,x:number,y:number,h:number,w:number,t:number,key:string,faces:readonly string[]=[key,key]){
  b.box('rubber',d,x,y,w+.072,t+.062,.149,dark)
  for(const s of sides){
    b.box('steel',d,x+s*w*.33,(h+y)/2,.035,h-y,.053,metal)
    b.face(faces[s>0?1:0],d+s*.078,x,y,w,t,s>0?PI:0)
  }
}

function waitingRoom(b:Batch,st:Platform,wall:number,s:number,f:number,labels:Labels){
  const d=st.d+b.course.dir*42,x=wall-s*.99
  b.box('steel',d,x,f+2.79,1.94,.219,7.24,0xc1c4be)
  b.box('base',d,x,f+3.13,1.11,.55,1.83,ivory)
  b.box('glass',d,x-s*.93,f+1.33,.083,2.68,7.17,0x9ab4bd)
  for(let j=-2;j<=2;j++)b.box('steel',d+j*1.78,x-s*.94,f+1.35,.091,2.76,.11,metal)
  for(const k of sides){
    b.box('glass',d+k*3.56,x,f+1.33,1.91,2.66,.073,0x89a9b2)
    b.box('steel',d+k*3.59,x,f+2.41,1.93,.51,.099,metal)
    b.box('paint',d+k*3.59,x,f+1.22,1.89,.053,.097,blue)
    b.box('steel',d+k*3.53,x+s*.91,f+1.33,.112,2.72,.13,metal)
    if(labels.waiting)b.face(labels.waiting,d+k*3.647,x,f+2.4,1.82,.228,k>0?PI:0)
    for(let j=0;j<3;j++){
      const u=d+k*(.89+j*.71)
      b.box('paint',u,x+s*.47,f+.49,.55,.112,.58,0xad6841)
      b.box('steel',u,x+s*.51,f+.23,.23,.46,.11,metal)
      b.box('paint',u,x+s*.76,f+.73,.083,.47,.58,0xad6841)
    }
  }
}

function downstairs(b:Batch,st:Platform,x:number,f:number,labels:Labels){
  const d=st.d
  underpassSteps(b,d,x,f)
  underpassEnd(b,d,x,f,false)
  b.box('bumps',d-7.24,x,f+.011,2.14,.025,.37)
  for(const s of sides){
    const q=x+s*1.09
    b.box('porcelain',d,q,f+.48,.12,.96,14.11,ivory)
    b.sweep('oksu-mosaic',d-7,d+7,[[q+s*.067,f],[q+s*.067,f+.97]],0xffffff,1.02)
    b.pipe('steel',d-7,d+7,q,f+1.02,.059,metal)
  }
  b.box('steel',d+7,x,f+.49,2.25,.98,.09,metal)
  panel(b,d-7.1,x,f+2.49,5.13,2.39,.6,labels.exit)
}

const landing=7.66
function upstairs(b:Batch,st:Platform,x:number,f:number,labels:Labels){
  const at=(t:number)=>st.d+t*b.course.dir
  for(const s of sides){
    const low=at(s*18.2),high=at(s*5),start=Math.min(low,high),end=Math.max(low,high)
    for(let j=0;j<40;j++){
      const h=(landing-f)*(j+1)/40,t=18.2-.33*(j+.5),d=at(s*t)
      b.box('granite',d,x,f+h/2,3.06,h,.34,0x93b0a4)
      b.box('steel',at(s*(t+.14)),x,f+h,3.06,.022,.049,metal)
    }
    for(const offset of [0,-1.52,1.52]){
      const q=x+offset
      if(offset)b.box('base',(start+end)/2,q,f+.42,.087,.84,end-start,green)
      for(const height of [.64,1.04])b.rod('steel',b.coord(low,q,f+height),b.coord(high,q,landing+height),.047,ivory)
      for(let i=0;i<=10;i++){
        b.box('steel',low+(high-low)*i/10,q,f+.54+i*(landing-f)/10,.057,1.08,.063,metal)
      }
    }
    panel(b,at(s*18.55),x,f+2.78,5.46,3.1,.775,labels.exit)
  }
}

function lowerHall(b:Batch,st:Platform,mid:number,out:number){
  // Red cross-girders above both tracks, with a clear opening over
  // the two flights of stairs. Its glazing meets the walkway on the north.
  b.box('base',st.d,mid,landing-.19,2*out+.42,.38,10.18,ivory)
  b.box('paint',st.d,mid,11.21,2*out+.62,.34,40.3,0xa5acaa)
  for(const s of sides){
    const face=st.d+s*5
    b.box('paint',face,mid,landing-.55,2*out+.5,.51,.26,red)
    b.box('steel',face,mid,landing-.79,2*out+.52,.083,.47,0xb93c24)
    b.box('glass',face,mid,landing+1.52,2*out-8,3.07,.062,0x78a29a)
    for(const h of [.2,1.13,2.85])b.box('steel',face,mid,landing+h,2*out-8,.061,.072,metal)
    const axis=mid+s*out
    for(const h of [3.8,7.51,10.67])b.box('paint',st.d,axis,h,.26,.22,40,green)
    for(const is of sides){
      b.box('glass',st.d+is*12.55,axis,7.31,.051,7.05,14.99,0x95c3aa)
      b.box('base',st.d+is*12.55,axis,9.48,.122,2.89,14.98,smoke)
    }
    for(let j=-4;j<=4;j++){
      const d=st.d+j*5
      b.box('paint',d,axis,6.1,.22,9.96,.26,green)
      if(s===1)b.box('base',d,mid,10.86,2*out,.36,.216,green)
    }
    b.box('glass',st.d,axis,7.32,.058,7.11,10,0x7baca0)
    // The glazed end above the train entrance follows the barrel profile.
    const end=st.d+s*20
    for(let i=-15;i<=15;i++){
      const x=i*out/15.5,w=out/15.5
      const h=7.3-4.55*Math.sqrt(1-(x/out)**2)
      b.box('oksu-polycarbonate',end,mid+x,11-h/2,w+.01,h,.069,0xb7cec5)
      b.box('paint',end,mid+x-w/2,11-h/2,.051,h,.105,green)
    }
  }
}

// In plan, the walkway bends once between 335 and K114. Use the same world
// coordinates in both scenes, following OSM 381944638. Keep the soffit of
// the adjacent road at Dongho-ro free above the low, glazed shoulders.
type Point3=[number,number,number]
const unit=new BoxGeometry(),piece=new Object3D()
const drum=new CylinderGeometry(1,1,1,24),cap=new CylinderGeometry(.79,1,1,24)
function section(b:Batch,p:Point,q:Point){
  const [x,z]=p,dx=q[0]-x,dz=q[1]-z,yaw=Math.atan2(dx,dz),len=Math.hypot(dx,dz)
  const box=(key:string,u:number,y:number,w:number,h:number,color:number,length=len,t=len/2,angle=0,pitch=0)=>{
    piece.position.set(x+(t*dx+u*dz)/len,y,z+(t*dz-u*dx)/len)
    piece.rotation.set(pitch,yaw,angle,'YXZ')
    piece.scale.set(w,h,length)
    piece.updateMatrix()
    b.add(unit,key,piece.matrix,color)
  }
  const arc=(path:Point[],color:number,thickness:number,length=len,t=len/2)=>{
    for(let i=1;i<path.length;i++){
      const [l,a]=path[i-1],[r,z]=path[i]
      box('paint',(l+r)/2,(a+z)/2,Math.hypot(r-l,z-a)+.028,thickness,color,length,t,Math.atan2(z-a,r-l))
    }
  }
  return {len,box,arc}
}

function interchange(b:Batch){
  const route:Point[]=[[3519.2,2778.9],[3548,2766],[3594.4,2825.8]]
  const floor=23.76
  const roof:Point[]=[[-3.5,25.31],[-3.25,25.98],[-2.66,26.36],[2.66,26.36],[3.25,25.98],[3.5,25.31]]
  for(let j=1;j<route.length;j++){
    const {len,box,arc}=section(b,route[j-1],route[j])
    const bays=Math.ceil(len/2.35)
    box('cement',0,floor-.31,7.34,.62,0xb3b1a2,len+.44)
    arc(roof,0xb5cdca,.128,len+.25)
    for(const s of sides){
      box('base',s*3.54,floor+.42,.17,.85,ivory)
      box('paint',s*3.55,floor-.17,.25,.37,green)
      box('glass',s*3.52,24.92,.05,.82,0x92c4ad)
      box('strip',s*3.46,25.2,.041,.044,0xb4e2ca)
    }
    for(let i=0;i<=bays;i++){
      const t=i*len/bays
      for(const s of sides)box('paint',s*3.52,24.57,.14,1.71,green,.109,t)
      arc(roof,green,.181,.106,t)
      // Pass above both arms of Ttukseom-ro (519060515 / 921827549).
      if(j===1?i===9:i===4||i===19||i===27){
        box('cement',0,22.76,7.46,.88,0x9f9a8e,1.34,t)
        box('column',0,15.15,1.63,14.42,0xb0ada0,1.32,t)
      }
    }
  }
  // The turn is oblique. Round the outside to the same width as the
  // passage, with a continuous sill and cornice around the corner.
  const corner=(key:string,y:number,r:number,h:number,color:number,taper=false)=>{
    piece.position.set(3548,y,2766)
    piece.rotation.set(0,0,0)
    piece.scale.set(r,h,r)
    piece.updateMatrix()
    b.add(taper?cap:drum,key,piece.matrix,color)
  }
  corner('cement',23.46,3.73,.65,0xa8a99b)
  corner('paint',23.59,3.71,.39,green)
  corner('base',24.21,3.66,.89,ivory)
  corner('glass',24.99,3.56,.92,0x8fbfa7)
  corner('paint',25.32,3.64,.15,green)
  corner('paint',25.87,3.58,1,0xb5cdca,true)
  b.block('column',3548,15.51,2766,1.78,15.31,1.78,0xafae9d)
}

// Centre points sampled from the two running alignments. The outer
// approaches blend into background tracks. Dongho Bridge takes over
// at [3535.4,2807]. The active route always uses its own profile.
const upper:Point3[]=[
  [3420,2367.8,24.98],[3421.6,2388.8,25.28],[3424.8,2428.6,25.85],[3428,2468.5,26.42],
  [3431.5,2508.3,26.99],[3435.7,2543,27.47],[3440.7,2572.4,27.72],[3446.8,2601.7,27.79],
  [3453.8,2625.5,27.79],[3459.8,2644.6,27.79],[3466.2,2663.4,27.79],[3473.2,2682.1,27.79],
  [3480.4,2700.8,27.79],[3488.4,2718.9,27.79],[3497.5,2736.6,27.79],[3506.8,2754.3,27.79],
  [3516.1,2772,27.79],[3528,2794,27.79],[3535.4,2807,27.78]
]
const lower:Point3[]=[
  [3314,3227.65,10.8],[3340.7,3173,12.1],
  [3375.9,3101.2,14.25],[3393.8,3065.5,15.18],[3412.5,3030.2,15.85],[3432.6,2995.8,16.08],
  [3455.7,2963.5,16.17],[3475.3,2941.1,16.13],[3495.9,2919.4,16.11],[3517.4,2898.7,16.1],
  [3532.5,2885.6,16.1],[3551.7,2869.7,16.1],[3571.3,2854.2,16.1],[3586.9,2841.7,16.1],
  [3618.2,2816.7,16.1],[3641.6,2798,16.1],[3665.1,2779.3,16.1],[3688.5,2760.6,16.1],
  [3711.9,2741.8,16.1],[3743.2,2716.8,16.11],[3774.3,2691.8,16.12],[3805.4,2666.5,16.14],
  [3835.8,2640.5,16.26],[3865.9,2614.1,16.49],[3895.4,2587,16.85],[3953.9,2532.4,17.46],
  [4012.3,2477.7,17.96],[4048.35,2444,18.1]
]

// The inactive railway replaces the two coarse background tracks only
// between matching OSM nodes. On Line 3 the outer ends descend/rise to
// the existing scenery grade, without changing the playable alignment.
function nearest(c:Course,x:number,z:number){
  const main=c.line.code==='K3'
  if(main?x<3240||x>4110||z<2380||z>3290:
    c.line.code!=='Kc'||x<3360||x>3600||z<2310||z>2860)return
  const path=main?lower:upper
  let best=60*60,level=0
  for(let i=1;i<path.length;i++){
    const [a,b,y]=path[i-1],[v,w,h]=path[i],dx=v-a,dz=w-b
    const t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz)))
    const r=(a+t*dx-x)**2+(b+t*dz-z)**2
    if(r<best){best=r;level=y+t*(h-y)}
  }
  if(level)return {offset:Math.sqrt(best),level}
}

export function oksuMapped(c:Course,x:number,z:number){
  return (nearest(c,x,z)?.offset??Infinity)<5
}

// The DEM contains roofs, highway decks and the hill above the Line 3
// tunnel portal. Trim only the protruding part of the adjacent slope.
export function oksuCut(c:Course,x:number,z:number,y:number){
  // Under the stacked viaducts the 32 m raster picks up Dongho-ro on
  // one course and the railway cutting on the other. Tie the six nodes
  // below the exposed stairs to the shared Hallimmal-gil pavement.
  if((c.line.code==='K3'||c.line.code==='Kc')&&x>3432&&x<3512&&z>2680&&z<2776){
    const weight=(1-smoothstep(16,40,Math.abs(x-3472)))*
      smoothstep(2680,2688,z)*(1-smoothstep(2752,2776,z))
    y+=(13.14-y)*weight
  }
  const p=nearest(c,x,z)
  if(!p)return y
  const end=c.line.code==='K3'
    ?Math.min(smoothstep(0,90,3228-z),smoothstep(0,90,4048-x))
    :Math.min(smoothstep(2365,2415,z),smoothstep(2645,2550,z))
  const blend=end*(1-smoothstep(22,58,p.offset))
  return y-Math.max(0,y-p.level+1.74)*blend
}

// Match both pairs of yard nodes individually. The raster at the foot
// of the embankment puts them 0.78 m apart vertically at the west joint.
// Their contact wire is referenced to the formation, 593 mm below rail.
function sceneryTrack(b:Batch,a:Point3,p:Point3,s:number,metro:boolean,i:number,station:boolean){
  const [x,z,y]=a,[v,w,h]=p
  const west=!metro&&i===1,east=!metro&&i===lower.length-1
  const along=Math.hypot(v-x,w-z)
  const ux=s*1.99*(w-z)/along,uz=-s*1.99*(v-x)/along
  const [x0,z0,y0]=west?(s>0?[3311.9,3226.2,11.158]:[3316,3229.1,10.378]):[x+ux,z+uz,y]
  const [x1,z1,y1]=east?(s>0?[4046.8,2442.5,18.239]:[4049.9,2445.5,17.966]):[v+ux,w+uz,h]
  const {box,len}=section(b,[x0,z0],[x1,z1])
  const level=(f:number)=>y0+(y1-y0)*f
  const length=Math.hypot(len,y1-y0)
  const pitch=-Math.atan2(y1-y0,len)
  const bed=west||east?.94:.34
  box('stone',0,level(.5)-.235-bed/2,4,bed,metro?0x635e52:0x887465,length+.18,len/2,0,pitch)
  // 72 mm heads, 1435 mm between the gauge faces.
  for(const k of sides)box('steel',k*.7535,level(.5)-.0835,.072,.167,0x847365,length+.23,len/2,0,pitch)
  const wire=(base:number,yard:number)=>{
    const start=y0+(west?yard-.593:base)
    const end=y1+(east?yard-.593:base)
    box('steel',0,(start+end)/2,.039,.039,dark,Math.hypot(len,end-start)+.15,len/2,0,-Math.atan2(end-start,len))
    return (f:number)=>start+(end-start)*f
  }
  const contact=wire(5.2,5.19)
  if(station)return
  const messenger=wire(6.09,5.98)
  const sleepers=Math.round(len/.65)
  for(let j=0;j<sleepers;j++){
    const f=(j+.5)/sleepers
    const tone=[0x84786a,0x8d8174,0x807468,0x948677][(i*3+j*7)%4]
    box('sleeper',0,level(f)-.224,2.54,.121,tone,.246,len*f,0,pitch)
  }
  const wires=Math.ceil(len/5)
  for(let j=0;j<wires;j++){
    const f=(j+.5)/wires
    box('steel',0,(contact(f)+messenger(f))/2,.021,messenger(f)-contact(f),metal,.026,len*f)
  }
}

function otherLine(b:Batch,metro:boolean){
  const path=metro?upper:lower,frame=metro?orange:green
  const outer=metro?7.78:10.71,roof=metro?5.26:3.8,cols=metro?5.64:outer
  for(let i=1;i<path.length;i++){
    const [x,z,y]=path[i-1],[v,w,h]=path[i]
    const {box,len,arc}=section(b,[x,z],[v,w])
    const station=metro?i>=8&&i<=17:i>=10&&i<=17
    const hall=!metro&&i===14
    const width=station?outer:4.52,deck=(h+y)/2
    const pitched=(u:number,top:number,span:number,height:number,material:string,color:number)=>{
      piece.position.set((x+v)/2+u*(w-z)/len,deck+top,(z+w)/2-u*(v-x)/len)
      piece.rotation.set(-Math.atan2(h-y,len),Math.atan2(v-x,w-z),0,'YXZ')
      piece.scale.set(span,height,len+Math.min(.94,Math.abs(u)*.146+.17))
      piece.updateMatrix()
      b.add(unit,material,piece.matrix,color)
    }
    const joint=!metro&&(i===1||i===path.length-1)
    pitched(0,joint?-1.29:-1.03,width*2,joint?.76:1.28,'cement',0x8e8983)
    const count=Math.ceil(len/26)
    for(let j=0;j<count;j++){
      const t=len*(j+.5)/count
      // The short southern link is borne by Dongho Bridge. Keep the
      // parallel approach to Hannam clear of the road on the uphill side.
      if(metro&&(i===14||i===path.length-1))continue
      const foot=station&&metro?22.3:y+(h-y)*t/len-1.55
      const entry=metro&&i===12
      const offset=!metro&&x<3433?-3.48:entry?1.34:0
      box('column',offset,foot/2,offset?2.05:3.26,foot,entry?orange:0xa49e93,1.99,t)
      box('cement',0,foot-.33,width*1.9,.74,metal,2.01,t)
    }
    for(const s of sides){
      sceneryTrack(b,path[i-1],path[i],s,metro,i,station)
      if(!station){
        pitched(s*4.46,joint?-.44:-.18,.17,joint?1.25:.73,'cement',0x888a89)
        pitched(s*4.46,.99,.058,.061,'steel',metal)
        const n=Math.ceil(len/5)
        for(let j=0;j<n;j++)box('steel',s*4.46,y+(h-y)*j/n+.47,.061,1.12,metal,.073,len*j/n)
        continue
      }
      box('base',s*(outer+3.7)/2,deck+.39,outer-3.7,1.51,ivory,len+.61)
      box('glass',s*3.84,deck+2.43,.079,2.63,0x79acbc,len+.26)
      box('base',s*3.84,deck+3.74,.22,.47,ivory,len+.26)
      box('paint',s*outer,deck+1.64,.22,1,frame,len+.8)
      box('glass',s*outer,deck+3.03,.128,2.12,0x76999d,len+.77)
      const n=Math.ceil(len/3.6)
      for(let j=0;j<n;j++)box('steel',s*outer,deck+2.73,.107,2.95,metal,.09,j*len/n)
      if(metro)box('base',s*(outer+cols)/2,deck+4.79,outer-cols+.25,.92,0xb7bab3,len+.82)
    }
    if(!station){
      const n=Math.ceil(len/45)
      for(let j=0;j<n;j++){
        const t=len*(j+.5)/n
        const at=y+(h-y)*t/len
        for(const s of sides)box('steel',s*3.45,at+3.1,.17,6.56,metal,.23,t)
        box('steel',0,at+6.32,7.46,.19,metal,.21,t)
        for(const s of sides)box('base',s*1.99,at+5.77,.05,1.17,dark,.05,t)
      }
    }else if(hall){
      box('base',0,deck+11.2,22.24,.38,0xb4bcb8,len+.37)
      box('paint',0,deck+7.36,22,.66,red,10)
      for(const s of sides){
        box('glass',s*outer,deck+7.15,.15,7.76,0x579280,len+.34)
        box('paint',s*outer,deck+9.79,.23,2.24,smoke,len+.34)
        box('glass',0,deck+9.41,2*outer,3.2,0x8fadb7,.17,s<0?0:len)
        for(let j=0;j<=8;j++)box('paint',s*outer,deck+7.1,.27,8.1,green,.22,len*j/8)
      }
    }else{
      const path:Point[]=Array.from({length:11},(_,k)=>{
        const angle=k*PI/10
        return [cols*Math.cos(angle),deck+roof+(metro?5.01:4.55)*Math.sin(angle)]
      })
      arc(path,metro?0xaababc:0xadafae,.157,len+.67)
      const n=Math.ceil(len/(metro?3.5:5))
      for(let j=0;j<n;j++)arc(path,frame,.26,.138,len*j/n)
      // Close the platform ends, leaving a full-height opening over
      // both tracks. Keep the same exposed edge truss in the far view.
      const first=metro?8:10
      if(i===first||i===17){
        const t=i===first?-.36:len+.36
        arc(path,frame,.27,.18,t)
        for(const s of sides){
          box('glass',s*(outer+3.7)/2,deck+2.68,outer-3.7,2.97,0x81aeb2,.11,t)
          box('paint',s*(outer+3.7)/2,deck+3.81,outer-3.7,.23,frame,.18,t)
          box('paint',s*cols,deck+roof/2,.24,roof,frame,.22,t)
          if(metro)box('paint',s*(outer+cols)/2,deck+4.75,outer-cols+.25,.98,ivory,.12,t)
        }
      }
    }
  }
}

function upperHall(b:Batch,labels:Labels){
  const land=vergeLand.get(b.course)
  // The concourse is tucked under the curved platforms. Vertical cores and
  // access stairs follow OSM 154828/154933-series footways and exit nodes.
  for(let i=8;i<=17;i++){
    const [x,z]=upper[i-1],[u,v]=upper[i]
    const {box,len}=section(b,[x,z],[u,v])
    box('cement',0,22.02,16.49,.57,0xa7a397,len+.76)
    box('base',0,24.52,15.39,4.32,0xb9b6ac,len+.72)
    for(const s of sides){
      box('tile',s*7.84,24.38,.26,4.02,0xd2c6b2,len+.72)
      box('paint',s*7.99,24.94,.14,1.21,0x394d57,len+.71)
      for(const h of [22.23,22.42])box('paint',s*8,h,.14,.14,h>22.3?blue:orange,len+.74)
      const n=Math.ceil(len/2.04)
      for(let j=0;j<n;j++)box('base',s*8.04,24.94,.123,1.25,metal,.136,j*len/n)
    }
  }
  // The shop under the station by the subway stairs. KRIC 4099, photo 105.
  const shop=section(b,[3473.5,2698],[3480.7,2716.5])
  shop.box('column',-5.82,14.8,.82,13.6,orange,.87,-5.43)
  shop.box('tile',0,17.61,9.64,8.72,0xc9b9ad)
  for(const s of sides){
    shop.box('paint',s*4.86,15.71,.156,4.66,smoke)
    for(let j=0;j<13;j++)shop.box('steel',s*5,15.61,.157,4.41,ivory,.093,j*shop.len/13)
    shop.box('base',s*5,18.19,.18,.99,0xdbd9d1)
    for(let j=0;j<3;j++)shop.box('strip',s*4.99,14.91+.65*j,.1,.061,ivory)
  }
  shop.box('steel',0,18.17,9.91,1.82,ivory,.18,-.12)
  if(labels.daiso)shop.box(labels.daiso,0,18.09,8.87,1.55,0xffffff,.074,-.24)
  shop.box('paint',0,15.12,9.77,4.21,0x334856,.14,-.08)
  for(let j=-3;j<=3;j++){
    const u=1.34*j
    shop.box('steel',u-.64,15.17,.063,4.21,metal,.165,-.17)
    for(let i=0;i<5;i++){
      const y=14.18+i*.43
      if(Math.abs(u)<.1)continue
      shop.box('base',u,y,1.24,.053,ivory,.129,-.182)
      for(let k=-2;k<=2;k++){
        const tone=[0xb0bd9d,0xb16146,0xd5b973,0x67adcb,0xe3d8aa][(i+j+k+5)%5]
        shop.box('dim',u+k*.223,y+.179,.165,.298,tone,.094,-.19)
      }
    }
    shop.box('glass',u,15.45,1.24,3.54,0xbfd7db,.036,-.287)
    shop.box('strip',u,16.79,1.24,.078,ivory,.048,-.302)
  }
  // The ground mesh has a dip next to the road cut. Carry the whole
  // forecourt down to grade, including its return under the shopfront.
  const floor=(x:number,z:number)=>Math.max(11,Math.min(16,(land?.ground?.(x,z)??13.2)+.14))
  const apron=Math.max(13.34,floor(3473,2697))
  shop.box('cement',0,4+apron/2,10.2,apron-8,0x999890)
  for(let i=0;i<11;i++)shop.box('cement',0,4+apron/2-i*.085,11.7,apron-8-i*.17,
    i?0x989285:0xb3ac9d,4.86+i*.325,-2.36-i*.1625)
  shop.box('bumps',0,apron+.015,.38,.03,0xe6b531,4.21,-2.45)
  // Footbridges to the two split stairs at exits 1/2 and 5/6.
  for(const [a,p] of [
    [[3479,2692],[3494,2687]],[[3475,2693],[3460,2697.5]],[[3510,2765],[3493,2770]]
  ] as [Point,Point][]){
    const {box,len}=section(b,a,p)
    box('cement',0,21.83,4.26,.76,0x9f9686,len+.43)
    box('base',0,25.35,4.46,.2,0xadb2b4,len+.35)
    for(const s of sides){
      box('glass',s*2,23.69,.11,3.21,smoke,len-2,(len-2)/2)
      box('paint',s*2.1,21.63,.25,.71,orange)
      for(let j=0;j<=5;j++)box('steel',s*2,23.69,.15,3.19,metal,.156,len*j/5)
      box('paint',s*1.45,16.65,.56,10.1,orange,.64,len-1.3)
    }
  }
  // Keep the two flights to exits 5 and 6 just east of the service lane.
  // The centre of that lane overlaps the original entrance nodes in the
  // lower-resolution streets layer. Preserve the shared top landing
  // and leave space beside the utility span from (3449.5,2680.8).
  for(const [a,p] of [
    [[3460,2697.5],[3453.4,2680]],[[3460,2697.5],[3467.1,2717]],
    [[3494,2687],[3486,2654]],[[3493,2770],[3479,2742]]
  ] as [Point,Point][]){
    const {box,len}=section(b,a,p)
    const walk=Math.max(0,len-16.64),pause=1.12,run=(len-walk-2*pause)/3
    const street=p[1]>=2717
    const level=street?13.36:floor(...p),fall=(22.21-level)/3,n=Math.ceil(fall/.172)
    const rail=(start:number,y:number,l:number,drop:number)=>{
      const tilt=Math.atan2(drop,l),length=Math.hypot(l,drop)+.056
      const count=Math.ceil(l/1.4)
      for(const s of sides){
        for(const [offset,h,key,c] of [[-.19,.53,'paint',0xb95936],[.54,.047,'steel',metal],
            [1.06,.072,'steel',ivory]] as const)
          box(key,s*1.86,y+offset-drop/2,.118,h,c,length,start+l/2,0,tilt)
        for(let i=0;i<count;i++)box('steel',s*1.86,y+.51-i*drop/count,.066,1.12,metal,.066,start+i*l/count)
      }
    }
    if(walk){
      box('cement',0,21.83,3.72,.76,ivory,walk+.03,walk/2)
      for(let t=11;t<walk;t+=15)box('column',0,16.18,1.34,10.9,metal,1.43,t)
      rail(0,22.21,walk,0)
    }
    for(let flight=0;flight<3;flight++){
      const start=walk+(run+pause)*flight,y=22.21-fall*flight
      rail(start,y,run,fall)
      for(let i=0;i<n;i++){
        const top=y-fall*(i+1)/n,t=start+(i+.5)*run/n
        box('cement',0,top-.24,3.69,.48,0x918f87,run/n+.017,t)
        box('base',0,top-.008,3.66,.038,0x655f55,.043,t+run/(2*n)-.009)
      }
      if(flight<2){
        const h=y-fall
        box('cement',0,h-.24,3.69,.48,0xa09c94,pause+.033,start+run+pause/2)
        box('column',0,(h+8)/2,1.1,h-8,metal,.96,start+run+pause/2)
        rail(start+run,h,pause,0)
      }
    }
    box('bumps',0,level+.012,3.71,.024,0xf0c05a,.37,len+.35)
    for(let i=0;i<(street?1:3);i++)box('cement',0,4+level/2-i*.085,3.82,level-8-i*.17,
      0xafa99d,1.78+i*.29,len+.44+i*.145)
  }
  // Join the two landings to the edge of the mapped pavement. Neither
  // extension reaches into the traffic lanes or the Dongho-ro supports.
  for(const [p,q] of [
    [[3467.68,2717.9],[3464.57,2719.71]],[[3478.7,2742],[3477.03,2737.35]]
  ] as [Point,Point][]){
    const {box,len}=section(b,p,q)
    box('cement',0,10.66,2.73,5.32,0x99968e,len+.23)
    box('granite',0,13.326,2.72,.022,0xbab8ad)
  }
}
