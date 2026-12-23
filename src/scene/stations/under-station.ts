import type {Platform} from '../../course.ts'
import {HALF,type Batch} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import {gapAt,sidingAt} from '../way.ts'
import {middle} from './gyeongin-halls.ts'

// Surface stations of Line 1 with raised tracks have the hall under the platforms and
// a front towards one square. The extent along the track and the depth of the
// front are those of the mapped building (building=train_station); heights,
// colours and the bay pattern are read off the photographs. Metres along the
// track count towards Seoul and `side` 1 is the right-hand side seen that way.
type Front={
  from:number;to:number;side:1|-1;at:number;width:number;deep:number
  wall:number;lower:number;glass:number;roof:number
  shape:'curve'|'arch'|'slab'|'piers'|'gate'
  /** Slab fronts: window bands as height above the square, height and the
   *  number of separate windows (0 for one long band). */
  rows?:[number,number,number][]
  /** Canopy over the doors, top above the square, and a top which rises in a quarter arc. */
  canopy?:number;top?:number;swoop?:boolean
  /** A metal upper part which rises and overhangs at the right-hand end. */
  prow?:boolean
}
const fronts:Record<string,Front>={
  // Soyosan (#25122, #30980): stone panels around a wide dark window. The hall
  // reaches 39 m from the track, as on the map.
  '100':{from:-42,to:41,side:-1,at:-1,width:35,deep:27.6,wall:0xb3a89c,lower:0xb5b0a7,glass:0x4f7a74,roof:0xa9a59d,shape:'slab',rows:[[5,2.9,0]],canopy:0x2459a8},
  // Bosan (#32209, #38908): sky-blue ground floor under white panels.
  '102':{from:-104,to:104,side:1,at:0,width:40,deep:3.6,wall:0xdfe3e4,lower:0x6aa9bd,glass:0x6fb3bd,roof:0xc4c9ca,shape:'slab',rows:[[4.7,3.4,0]],canopy:0x5fa9c9},
  // Dongducheonjungang (#19159, #20195): a white arch over the glazing.
  '103':{from:-104,to:104,side:1,at:0,width:42,deep:9,wall:0xe6e4dc,lower:0xd3d3cd,glass:0x3b4f52,roof:0xc5c8c6,shape:'arch'},
  // Jihaeng (#18961, #2521): a roof curving down over the glazing, two white
  // wings and blue panels below the glazed platforms.
  '104':{from:-104,to:104,side:1,at:0,width:44,deep:6.4,wall:0xe3e5e3,lower:0x5f8aa3,glass:0x33444a,roof:0xb6babb,shape:'curve'},
  // Deokjeong (#18962).
  '105':{from:-51,to:10,side:-1,at:-20,width:50,deep:7,wall:0xd8d8d3,lower:0xc3c2bc,glass:0x6f7f84,roof:0xb7b7b1,shape:'slab',rows:[[6.9,1.3,8]],canopy:0xc9c9c4},
  // Deokgye (#24936, #32195): grey panels above a row of piers.
  '106':{from:-104,to:104,side:1,at:0,width:62,deep:4.4,wall:0xc6c8c5,lower:0x8f8a83,glass:0x3b4a50,roof:0x9fa4a5,shape:'piers'},
  // Yangju (#25127, #32191): white panels over a teal ground floor.
  '107':{from:-104,to:97,side:1,at:-4,width:56,deep:4.6,wall:0xdadedf,lower:0x5fa3a3,glass:0x5a6d76,roof:0xbfc4c5,shape:'slab',rows:[[5.4,1.05,14],[7.9,.6,14]],canopy:0x3a6fb4},
  // Nogyang (#20630, #31612, #34335).
  '108':{from:-104,to:104,side:1,at:0,width:60,deep:8,wall:0xc9c7c1,lower:0xa9a39b,glass:0x5c93b4,roof:0x9ea3a4,shape:'slab',rows:[[4.6,3.3,0]],canopy:0x6d7f8b},
  // Ganeung (#20629, #31609, #34334): pale panels on thick round piers.
  '109':{from:-104,to:102,side:1,at:0,width:84,deep:6,wall:0xd2d0c7,lower:0x37726c,glass:0x3f7d78,roof:0x5d7580,shape:'piers'},
  // Mangwolsa (#24937, #2182): orange panels which rise in a quarter arc.
  '112':{from:-104,to:104,side:-1,at:0,width:40,deep:3.4,wall:0xc87038,lower:0xb9bbb8,glass:0x3f5560,roof:0x5e87a8,shape:'slab',swoop:true},
  // Dobong (#18964, #27052): a long beige wall over the street.
  '114':{from:-104,to:104,side:1,at:0,width:70,deep:3.4,wall:0xbcae97,lower:0x8b7668,glass:0x3d4446,roof:0xa8a196,shape:'piers'},
  // Banghak (#18464, #1108): a single-storey porch with a blue eave.
  '115':{from:-104,to:104,side:1,at:0,width:9,deep:3.6,wall:0xe0dfd9,lower:0xc9c7c0,glass:0x44565c,roof:0x4f9fce,shape:'slab',top:4.1},
  // Sema (#19091, #31595), Ssangyong (#19116, #31552), Tangjeong (#42592,
  // #31541) and Baebang (#19100, #31538) on the lines to Sinchang.
  'P158':{from:-100,to:104,side:1,at:0,width:15,deep:6,wall:0xcfcdc6,lower:0xc3c1ba,glass:0x3f4a4c,roof:0xb0aea7,shape:'gate',top:7},
  'P171':{from:-103,to:104,side:1,at:0,width:60,deep:3.4,wall:0xd3c4bd,lower:0xc9bab2,glass:0x5f8d8c,roof:0xb9b3ae,shape:'slab',rows:[[5,2.7,5]],canopy:0x9fc4bd},
  'P173':{from:-100,to:104,side:1,at:0,width:46,deep:5,wall:0xa9aaa7,lower:0xc7a983,glass:0x3f7f76,roof:0xa3a6a6,shape:'slab',canopy:0xb4bab5,prow:true},
  'P174':{from:-45,to:13,side:1,at:-4,width:0,deep:0,wall:0xe2e5e4,lower:0xc9ccca,glass:0xb9c9ca,roof:0xd3d8d8,shape:'slab'}
}

const pillared=new Set(['100','103','105','106','107','108','109','112','P158','P171','P173'])

export function underStation(b:Batch,st:Platform,aprons:Apron[],pillar:string,name?:string,band?:string){
  const row=fronts[st.stop.code],c=b.course,drop=st.platformDepth
  if(!row||drop===undefined||drop>-4.5)return
  // Window glass reflects the sky; the plain colour of the pane reads too dark.
  const v={...row,glass:[16,8,0].reduce((sum,o)=>sum|Math.min(255,Math.round((row.glass>>o&255)*1.35+34))<<o,0)}
  const flip=c.dir*c.layoutSign(st.d),axis=(d:number)=>middle(c,d),m=middle(c,st.d)
  const p=st.d+c.dir*v.from,q=st.d+c.dir*v.to,a=Math.min(p,q),z=Math.max(p,q)
  const foot=drop-1.1,ground=drop+.02,head=-.12
  // Loops outside the islands run on the same deck.
  const g=gapAt(c,st.d),o=sidingAt(c,st.d),roads=[0,g,o,g-o]
  const l=Math.min(...aprons.map(v=>v.left),Math.min(...roads)-2.9)-m,r=Math.max(...aprons.map(v=>v.right),Math.max(...roads)+2.9)-m
  // Side walls under both platforms, in bays between pilasters.
  const bays=Math.max(2,Math.round((z-a)/8.4)),pitch=(z-a)/bays
  const at=st.d+c.dir*v.at,half=v.width/2,face=v.side*flip
  for(const s of [-1,1]){
    const x=(s<0?l:r)+s*.22,open=(d:number,w=0)=>s===face&&Math.abs(d-at)<half+w
    b.sweep('front-panel',a,z,[[x-s*.3,head],[x,head],[x,foot]],v.lower,2.4,8,axis)
    b.sweep('cement',a,z,[[x-s*.05,head-.55],[x+s*.16,head-.55],[x+s*.16,head],[x-s*.05,head]],0xb3b1aa,2.4,8,axis)
    for(let i=0;i<=bays;i++){
      const d=a+i*pitch
      if(open(d))continue
      b.box('cement',d,axis(d)+x+s*.06,(foot+head)/2,.3,head-foot,.62,0xaeaca5)
      const e=d+pitch/2
      if(i===bays||open(e,3))continue
      b.box('steel',e,axis(e)+x+s*.02,ground+2.05,.08,1.15,pitch-2.3,v.glass)
      for(const t of [-.25,0,.25])b.box('base',e+t*(pitch-2.3),axis(e)+x+s*.05,ground+2.05,.07,1.15,.07,0xd6d8d6)
      b.box('base',e,axis(e)+x+s*.07,ground+1.42,.14,.09,pitch-2.1,0xd6d8d6)
    }
  }
  // Cross walls close both ends below the deck.
  for(const [d,o] of [[a,-1],[z,1]]){
    const m=axis(d),p=(x:number,y:number)=>b.coord(d+o*.02,m+x,y)
    for(const t of [[l-.22,r+.22],[r+.22,l-.22]])
      b.quad('front-panel',p(t[0],foot),p(t[1],foot),p(t[1],-.9),p(t[0],-.9),v.lower,2.4)
  }
  // The vaults of Baebang are drawn on their own.
  if(!v.width)return
  // The front stands clear of the platform edge.
  const s=face,edge=(s<0?l:r)+s*.24,out=edge+s*v.deep
  const place=(d:number,x:number)=>axis(d)+x
  const box=(key:string,t:number,x:number,y:number,w:number,h:number,len:number,color:number)=>b.box(key,at+t,place(at+t,x),y,w,h,len,color)
  const top=v.top?ground+v.top:v.shape==='curve'?3.35:v.shape==='arch'?2.7:3.1,core=(edge+out)/2,deep=v.deep
  const quad=(key:string,pts:readonly (readonly [number,number,number])[],color:number,tile=2.4)=>{
    const g=pts.map(([t,x,y])=>b.coord(at+t,place(at+t,x),y))
    b.quad(key,g[0],g[1],g[2],g[3],color,tile);b.quad(key,g[3],g[2],g[1],g[0],color,tile)
  }
  // The end on the right hand of someone facing the front, in both directions.
  const right=s*c.layoutSign(st.d)
  // Tangjeong (#42592): the metal upper part rises and leans out to one end.
  const prow=(t:number)=>v.prow?Math.max(0,(right*t/half+.35)/1.35):0
  // Height of the curved roof at a share of its span, which starts 7 m
  // inside the outer edge of the platform.
  const span=deep+8.3,sheet=(u:number)=>9.75-5.1*u**1.8
  // Roof slab and the two ends.
  const plain=v.shape==='slab'||v.shape==='gate'
  if(v.shape!=='curve'&&!v.swoop&&!v.prow){
    box('base',0,core,top+.2,deep+.9,.4,v.width+.9,v.roof)
    box('cement',0,core,top-.06,deep,.12,v.width,0x9c9a93)
  }
  for(const k of [-1,1]){
    const y=v.swoop&&k*right<0?ground+4.2:top
    box('front-panel',k*(half-.15),core,(foot+y)/2,deep,y-foot,.3,v.wall)
  }
  if(v.shape==='piers'){
    // An upper storey on round piers with an open walk below it.
    const lift=ground+3.7
    box('front-panel',0,out-s*.16,(lift+top)/2,.32,top-lift,v.width,v.wall)
    box('cement',0,core,lift+.08,deep,.16,v.width,0xbdbab1)
    box('steel',0,out+s*.02,top-.95,.06,1,v.width-3,v.glass)
    const n=Math.round(v.width/6.4),step=v.width/n
    for(let i=0;i<=n;i++){
      const t=Math.max(-half+.5,Math.min(half-.5,-half+i*step))
      b.pole('base',at+t,place(at+t,out-s*.62),(foot+lift)/2,.46,lift-foot,0xc3c1b9)
      if(i<n)box('base',t+step/2,out+s*.05,top-.95,.06,1.04,.12,v.wall)
    }
    glazed(0,edge+s*.5,ground,lift,v.width-1.4)
  }else if(v.shape==='gate'){
    // Three arches in a stone block with leaning ends.
    const r=1.75,spring=ground+2.5,arches=[-4.4,0,4.4],n=10,cuts=[-half,half]
    for(const m of arches)for(let i=0;i<=n;i++)cuts.push(m-r*Math.cos(i/n*Math.PI))
    cuts.sort((p,q)=>p-q)
    const open=(t:number,m:number)=>spring+Math.sqrt(Math.max(0,r*r-(t-m)**2))
    for(let i=1;i<cuts.length;i++){
      const [p,q]=[cuts[i-1],cuts[i]],m=arches.find(m=>Math.abs((p+q)/2-m)<r)
      const [u,w]=m===undefined?[foot,foot]:[open(p,m),open(q,m)]
      quad('front-panel',[[p,out,u],[q,out,w],[q,out,top],[p,out,top]],v.wall)
      if(m!==undefined)quad('base',[[p,out,u],[q,out,w],[q,out-s*.7,w],[p,out-s*.7,u]],v.roof)
    }
    for(const m of arches)for(const k of [-1,1])box('base',m+k*(r+.02),out-s*.36,(foot+spring)/2,.7,spring-foot,.05,v.roof)
    for(const k of [-1,1])quad('front-panel',[[k*half,out,foot],[k*(half+1.9),out,foot],[k*half,out,top],[k*half,out,top]],v.wall)
    for(const k of [-1,1])quad('front-panel',[[k*(half+1.9),out,foot],[k*(half+1.9),edge,foot],[k*half,edge,top],[k*half,out,top]],v.wall)
    glazed(0,out-s*2.6,ground,ground+4.4,v.width-.6)
  }else if(v.shape==='slab'){
    // Panels above a glazed ground floor.
    const lift=ground+3.2,n=v.swoop?16:v.prow?12:1
    const rise=(t:number)=>v.swoop?ground+4.2+(top+1.3-ground-4.2)*Math.sqrt(Math.max(0,1-Math.min(1,(half-right*t)/v.width)**2)):top+3.4*prow(t)
    for(let i=0;i<n;i++){
      const p=-half+i*v.width/n,q=p+v.width/n
      quad('front-panel',[[p,out,lift],[q,out,lift],[q,out+s*1.7*prow(q),rise(q)],[p,out+s*1.7*prow(p),rise(p)]],v.wall)
      if(v.swoop||v.prow)quad('roof-deck',[[p,edge,rise(p)],[q,edge,rise(q)],[q,out+s*(.1+1.7*prow(q)),rise(q)],[p,out+s*(.1+1.7*prow(p)),rise(p)]],v.roof,1.6)
    }
    if(v.swoop){const t=right*half;quad('front-panel',[[t,edge,top],[t,out,top],[t,out,rise(t)],[t,edge,rise(t)]],v.wall)}
    if(v.prow){
      // The end overhangs the forecourt: a raked face with one large window,
      // carried by blue raking struts.
      const t=right*half,u=right*(half+1.2),w=right*(half+5),y=rise(t),back=edge+s*.6,face=out+s*1.7
      quad('front-panel',[[t,out,lift],[u,out,lift+.9],[w,face,y],[t,face,y]],v.wall)
      quad('front-panel',[[t,back,lift],[u,back,lift+.9],[w,back,y],[t,back,y]],v.wall)
      quad('roof-deck',[[t,back,y],[w,back,y],[w,face,y],[t,face,y]],v.roof,1.6)
      quad('cement',[[t,back,lift],[u,back,lift+.9],[u,out,lift+.9],[t,out,lift]],v.wall)
      quad('front-panel',[[u,back,lift+.9],[u,out,lift+.9],[w,face,y],[w,back,y]],v.wall)
      const at4=(h:number,k:number)=>[u+(w-u)*h+right*.04,back+(out+(face-out)*h-back)*k,lift+.9+(y-lift-.9)*h] as const
      quad('steel',[at4(.3,.15),at4(.3,.85),at4(.86,.85),at4(.86,.15)],v.glass)
      for(const k of [.15,.38,.62,.85])b.rod('paint',b.coord(at+at4(.3,k)[0],place(at+at4(.3,k)[0],at4(.3,k)[1]),at4(.3,k)[2]),b.coord(at+at4(.86,k)[0],place(at+at4(.86,k)[0],at4(.86,k)[1]),at4(.86,k)[2]),.05,0xc6cac9)
      for(const k of [.12,.88])for(const m of [-1.4,1.9]){
        const x=back+(out-back)*k,foot2=t+right*.4
        b.rod('paint',b.coord(at+foot2,place(at+foot2,x),ground),b.coord(at+t+right*m,place(at+t+right*m,x),lift+(m>0?1.5:0)),.14,0x2c559c)
      }
    }
    box('cement',0,core,lift-.06,deep,.12,v.width,0xbdbab1)
    glazed(0,out-s*1.1,ground,lift-.1,v.width-.5)
    const posts=Math.max(1,Math.round(v.width/8.6))
    for(let i=0;i<=posts;i++)box('front-panel',Math.max(-half+.45,Math.min(half-.45,-half+i*v.width/posts)),out-s*.42,(foot+lift)/2,.8,lift-foot,.86,v.lower)
    for(const [low,high,count] of v.rows??[]){
      const span=v.width-3,parts=count||1,pitch=span/parts,len=count?pitch*.72:span
      for(let i=0;i<parts;i++){
        const t=-span/2+(i+.5)*pitch,y=ground+low+high/2,bars=Math.max(2,Math.round(len/1.6))
        box('steel',t,out+s*.02,y,.06,high,len,v.glass)
        for(let j=1;j<bars;j++)box('base',t-len/2+j*len/bars,out+s*.05,y,.05,high,.06,0xd6d9d7)
        for(const h of high>2?[-.5,-.17,.17,.5]:[-.5,.5])box('base',t,out+s*.05,y+h*high,.06,.07,len+.06,0xd6d9d7)
      }
    }
    if(v.canopy!==undefined){
      const len=Math.min(v.width-2,24)
      box('paint',0,out+s*1.05,lift+.32,2.1,.5,len,v.canopy)
      box('base',0,out+s*1.04,lift+.05,2.06,.05,len-.1,0xdedcd4)
      for(let i=0;i<4;i++)b.rod('steel',b.coord(at-len/2+(i+.5)*len/4,place(at-len/2+(i+.5)*len/4,out+s*1.9),lift+.55),b.coord(at-len/2+(i+.5)*len/4,place(at-len/2+(i+.5)*len/4,out),lift+1.4),.03,0x9ba1a3)
    }
  }else{
    // Two solid wings with window strips and a glazed middle between them.
    const wing=Math.min(11,v.width*.25),inner=half-wing
    for(const k of [-1,1]){
      const t=k*(half-wing/2)
      box('front-panel',t,out-s*.16,(foot+top)/2,.32,top-foot,wing,v.wall)
      box('front-panel',k*inner,core,(foot+top)/2,deep,top-foot,.3,v.wall)
      if(v.shape==='curve')for(let y=ground+1.35;y<top-1;y+=1.95){
        box('steel',t,out+s*.015,y,.05,1.02,wing-3,v.glass)
        for(const o of [-.25,0,.25])box('base',t+o*(wing-3),out+s*.035,y,.06,1.02,.07,0xdcdedb)
      }
    }
    glazed(0,out-s*1.9,ground,ground+3,inner*2-.3)
    const low=ground+3.1
    box('base',0,out-s*1.1,low+.42,2.1,.84,inner*2-.3,v.wall)
    const head=v.shape==='curve'?sheet((7+deep-.95)/span)-.05:top
    box('steel',0,out-s*.95,(low+.84+head)/2,.1,head-low-.84,inner*2-.3,v.glass)
    const n=Math.max(4,Math.round(inner*2/2.1))
    for(let i=1;i<n;i++)box('base',-inner+i*inner*2/n,out-s*.89,(low+.84+head)/2,.07,head-low-.84,.08,0xcfd3d1)
    for(let y=low+2;y<head-.5;y+=1.25)box('base',0,out-s*.89,y,.07,.07,inner*2-.4,0xcfd3d1)
    for(const o of [-.33,.33])b.pole('base',at+o*inner*2,place(at+o*inner*2,out-s*.75),(foot+low)/2,.42,low-foot,0xd2d1cb)
  }
  function glazed(t:number,x:number,low:number,high:number,len:number){
    box('steel',t,x,(low+high)/2,.08,high-low,len,0x2b3639)
    const n=Math.round(len/2.2)
    for(let i=0;i<=n;i++)box('steel',t-len/2+i*len/n,x+s*.06,(low+high)/2,.08,high-low,.07,0x9ba1a3)
    box('steel',t,x+s*.06,low+2.3,.08,.09,len,0x9ba1a3)
    // Paving in front of the doors.
    quad('tile',[[t-len/2,x,ground+.06],[t+len/2,x,ground+.06],[t+len/2,out+s*1.4,ground+.06],[t-len/2,out+s*1.4,ground+.06]],0xbfb9ae,1.2)
  }
  if(v.shape==='curve'){
    // Sheet roof from the crown of the platform roof down over the front
    // (#18961), well above the two wings.
    const line=[0,.17,.33,1-(deep+1.3)/span,.6,.7,.8,.9,1].map(u=>[edge+s*(u*span-7),sheet(u)] as const)
    // Platform roof below the gables, the ribs of `barrel` near its shoulder.
    const below=(x:number)=>{const e=(edge-x)*s;return e<.05?top-.3:Math.min(8.6,5.1+e*.62)}
    for(let i=0;i<line.length-1;i++){
      const [x,y]=line[i],[u,w]=line[i+1]
      quad('roof-deck',[[-half-.7,x,y],[half+.7,x,y],[half+.7,u,w],[-half-.7,u,w]],v.roof,1.6)
      const inside=(edge-u)*s>-.05,foot=(x:number)=>inside?below(x-s*.06):top-.3
      for(const k of [-1,1])quad('front-panel',[[k*(half-.1),x,foot(x)],[k*(half-.1),u,foot(u)],[k*(half-.1),u,w-.05],[k*(half-.1),x,y-.05]],v.wall)
    }
    quad('front-panel',[[-half,line[0][0],8.2],[half,line[0][0],8.2],[half,line[0][0],line[0][1]],[-half,line[0][0],line[0][1]]],v.wall)
    // Clerestory over the wings, and their roofs.
    const back=out-s*2.4,y=sheet((7+deep-2.4)/span)
    box('steel',0,back,(top+y)/2,.1,y-top,v.width-.4,v.glass)
    for(let i=0;i<=20;i++)box('base',-half+.3+i*(v.width-.6)/20,back+s*.06,(top+y)/2,.07,y-top,.08,0xcfd3d1)
    for(const h of [.36,.7])box('base',0,back+s*.06,top+(y-top)*h,.07,.07,v.width-.6,0xcfd3d1)
    for(const k of [-1,1])box('base',k*(half-Math.min(11,v.width*.25)/2),core,top+.08,deep,.16,Math.min(11,v.width*.25)+.2,v.wall)
    const [x,w]=line[line.length-1]
    box('base',0,x,w-.16,.12,.34,v.width+1.5,0x8f9596)
  }
  if(v.shape==='arch'){
    // Segmental arch above the glazing.
    const n=14,span=half*.62,rise=3.1,pt=(i:number,k=1)=>{
      const w=-1+2*i/n
      return [w*span*k,top+.35+rise*k*Math.sqrt(Math.max(0,1-w*w))] as const
    }
    for(let i=0;i<n;i++){
      const [t,y]=pt(i),[u,w]=pt(i+1),[p,h]=pt(i,.88),[o,g]=pt(i+1,.88)
      quad('steel',[[p,out-s*.3,top+.35],[o,out-s*.3,top+.35],[o,out-s*.3,g],[p,out-s*.3,h]],v.glass)
      quad('base',[[p,out,h],[o,out,g],[u,out,w],[t,out,y]],v.wall)
      quad('roof-deck',[[t,edge-s*.5,y],[u,edge-s*.5,w],[u,out,w],[t,out,y]],v.roof,1.6)
    }
    for(let i=2;i<n;i+=2){const [t,y]=pt(i,.88);box('base',t,out-s*.26,(top+.35+y)/2,.06,y-top-.35,.09,0xd4d7d5)}
  }
  // Name pillar on the square: Deokjeong (#38890), Yangju (#38874), Ganeung
  // (#37565), Mangwolsa (#36868), Tangjeong (#42590) and Sema (#37518).
  if(pillared.has(st.stop.code)){
    const t=half<10?half+3:Math.max(half*.72,v.shape==='slab'?13.4:0),x=out+s*2.1
    box('granite',t,x,ground+.12,.75,.3,1.7,0x8f8d88)
    box('paint',t,x,ground+3,.4,5.7,1.24,0x2c3a4c)
    box('paint',t,x+s*.01,ground+5.55,.42,.5,1.26,0x23303f)
    b.face(pillar,at+t,place(at+t,x+s*.21),ground+3.75,1.06,2.915,s*HALF)
    b.face(pillar,at+t,place(at+t,x-s*.21),ground+3.75,1.06,2.915,-s*HALF)
  }
  if(band){
    const [x,y,w]=v.shape==='piers'?[out+s*.012,4.35,7]:v.shape==='gate'?[out+s*.02,5.5,7]:v.shape!=='slab'?[out-s*.03,3.52,7]:
      v.canopy!==undefined?[out+s*2.112,3.52,4.2]:[out+s*.02,v.top?3.6:3.75,v.top?3.6:7]
    b.face(band,at,place(at,x),ground+y,w,w*.117,s*HALF)
  }
  if(name&&st.stop.code==='P171'){
    // Ssangyong (#19116): white louvres over the middle windows.
    const x=out+s*.16,high=ground+6.35
    box('paint',0,x,high,.12,3.1,13.4,0xd9dddd)
    for(let i=0;i<12;i++)box('base',0,x+s*.09,high-1.43+i*.26,.07,.13,13.4,0xeceeed)
    for(const k of [-6.7,0,6.7])box('steel',k,x+s*.02,high,.2,3.16,.09,0x9aa1a3)
    b.face(name,at,place(at,x+s*.15),high,8,3,s*HALF)
  }else if(name){
    const loose=st.stop.code==='115'
    const high=loose?top+1.95:v.shape==='curve'?sheet(.5)+1.5:v.shape==='arch'?7.5:plain?v.prow?top+.4:top+(v.swoop?-1.6:1.6):4.75,x=loose?out+s*1.5:v.shape==='curve'?edge+s*(span*.5-7):v.shape==='arch'?out-s*.9:v.swoop?out+s*.22:v.prow?out+s*.9:out-s*1.1
    // Banghak (#18464): loose letters on rails, at the front of the porch roof.
    if(loose){
      for(const h of [-.72,.1,.62])box('steel',0,x+s*.12,high+h,.06,.06,5.2,0x6d7476)
      for(const k of [-2.3,0,2.3])box('steel',k,x+s*.08,high-.6,.07,2.7,.07,0x6d7476)
    }
    else box('paint',0,x,high,.4,2.1,5.6,0xc9cdcd)
    b.face(name,at,place(at,x+s*.215),high,5.4,2.025,s*HALF)
    if(!v.swoop&&!v.prow)for(const k of [-2,2])box('steel',k,x-s*.05,high-1.5,.09,1.1,.09,0x7d8486)
  }
}
