import * as T from 'three'
import {canvasMap,type LightMode} from './materials.ts'
import {random,type Batch} from './geometry.ts'
import type {SeoulLand} from './seoul-land.ts'
import {pavement} from './seoul-landmarks.ts'
import {onStreet} from './street-finish.ts'

type Site={x:number,z:number,angle:number,width:number,name:string,kind:string,floors?:number}
type Finish={title:string,detail:string,badge:string,body:number,accent:number,ink:number}
type Patch=[x:number,y:number,width:number,height:number]
const white=0xfdfbf6
const hex=(n:number)=>'#'+n.toString(16).padStart(6,'0')

// Lettering drawn locally. Palette, glazing and awning references:
// https://www.speconomy.com/news/articleView.html?idxno=316421
// https://www.foodbank.co.kr/news/articleView.html?idxno=64751
// https://gajaseoul.com/en/store/paris_baguette_gyodaebopjotown
// https://www.mk.co.kr/news/realestate/11354603
// https://kr.pinterest.com/pin/twosome-place-wayfinding-signage--267893877823593859/
// https://www.theventi.co.kr/new2022/store/index.html?page=66
// https://utravel.com.hk/spot/detail/40525/dunkin-donuts
// https://www.segye.com/newsView/20240617508841
const finishes:[RegExp,string,string,string,number,number,number][]=[
  [/스타벅스|STARBUCKS/,'STARBUCKS','','★',0x232a28,0x00754b,white],
  [/이디야|EDIYA/,'EDIYA COFFEE','이디야커피','E',0x16387a,0x244880,white],
  [/메가(MGC)?커피|MEGA(MGC)?COFFEE/,'MEGA MGC COFFEE','BIG SIZE   2 SHOT','M',0x363636,0xffce12,white],
  [/컴포즈|COMPOSE/,'COMPOSE COFFEE','컴포즈커피','C',0x302c2c,0xffba15,0xffdb67],
  [/투썸|TWOSOME/,'A TWOSOME PLACE','dessert cafe','A',0x323338,0xc0282f,white],
  [/빽다방|PAIK['’]?SCOFFEE/,'빽다방','PAIK’S COFFEE','빽',0xffdc2e,0x132e6f,0x132e6f],
  [/파리바게[뜨트]|PARISBAGUETTE/,'PARIS BAGUETTE','파리바게뜨','PB',0x124683,0x105194,white],
  [/뚜레쥬르|TOUSLESJOURS/,'TOUS les JOURS','뚜레쥬르','TLJ',0x154c40,0xba8754,0xfff9db],
  [/할리스|HOLLYS/,'HOLLYS','할리스','H',0x4a2626,0xb52738,white],
  [/커피빈|COFFEEBEAN/,'The Coffee Bean','& Tea Leaf','CB',0x4a374a,0x713a80,white],
  [/더벤티|THEVENTI/,'theVenti COFFEE','더벤티','V',0x622e74,0x72398b,0xe8f5ff],
  [/던킨|DUNKIN/,'DUNKIN’ DONUTS','','D',0x473835,0xea7521,0xffa443],
  [/^공차|GONGCHA/,'Gong cha','공차','茶',0xb51c28,0xd6212a,white],
  [/매머드|MAMMOTH/,'MAMMOTH COFFEE','매머드커피','M',0x333334,0xb55133,white]
]

function finish(s:Site):Finish{
  const key=s.name.replace(/\s/g,'').toUpperCase()
  for(const [pattern,title,detail,badge,body,accent,ink] of finishes)
    if(pattern.test(key))return {title,detail,badge,body,accent,ink}
  const bakery=s.kind==='bakery',light=(Math.floor(s.x+s.z)&1)===1
  return {title:s.name,detail:bakery?'BAKERY':'COFFEE',badge:bakery?'B':'C',
    body:light?0xede5d7:0x303c38,accent:bakery?0x9f5436:0x3b594b,ink:light?0x302824:white}
}

const sheetWidth=768,top=384,row=96
function graphics(c:CanvasRenderingContext2D,rows:Finish[]){
  const rand=random(9284)
  const rect=(x:number,y:number,w:number,h:number,col:string)=>{
    c.fillStyle=col;c.fillRect(x,y,w,h)
  }
  const dot=(x:number,y:number,r:number,col:string)=>{
    c.fillStyle=col;c.beginPath();c.arc(x,y,r,0,Math.PI*2);c.fill()
  }
  const text=(value:string,x:number,y:number,w:number,h:number,color:string,weight=800)=>{
    c.fillStyle=color
    c.font=weight+' '+h+'px "Inter Variable","Apple SD Gothic Neo","Noto Sans KR",sans-serif'
    c.textBaseline='middle';c.textAlign='center'
    c.fillText(value,x,y,w)
  }
  // Back bar, pendant lights, ceiling slats and a wall of cups behind tinted glass.
  const glow=c.createLinearGradient(0,0,0,216)
  glow.addColorStop(0,'#14201d');glow.addColorStop(.57,'#ba7d4a');glow.addColorStop(1,'#403325')
  c.fillStyle=glow;c.fillRect(0,0,768,216)
  for(let i=0;i<24;i++)rect(32*i,0,7,52,'#2b241d70')
  for(let i=0;i<3;i++){
    rect(245+94*i,57,91,60,'#221f1e')
    text(['COFFEE','DRINKS','DESSERT'][i],290+i*94,67,73,8,'#f8eace')
    for(let j=0;j<6;j++){
      rect(253+94*i,76+j*6,20+rand()*28,2,'#fffadcab')
      rect(315+94*i,76+j*6,13,2,'#fffadcab')
    }
  }
  for(const start of [8,538])for(let k=0;k<3;k++){
    const y=85+k*26
    for(let i=0;i<21;i++){
      const h=7+rand()*13,x=start+i*10.6
      rect(x,y-h,8,h,['#ede4cd','#692f21','#33241f','#cf8b46'][rand()*4|0])
      rect(x,y-h*.64,8,3,'#e7dbbe90')
    }
    rect(start,y,222,5,'#3c2a21')
    rect(start,y+5,222,1,'#ffd990')
  }
  rect(0,151,768,65,'#663f29')
  for(let i=0;i<130;i++)rect(i*6,151,2,65,'#301c1466')
  rect(0,149,768,3,'#ffdb86')
  for(let i=0;i<7;i++){
    const x=55+i*111,y=25+rand()*25
    rect(x,0,2,y,'#151b1b')
    c.shadowBlur=18;c.shadowColor='#ffbb46';dot(x,y,9,'#fff8d4');c.shadowBlur=0
    rect(x-13,y-9,26,10,'#272524')
  }
  rect(0,0,768,216,'#16333e38')
  for(const x of [46,94,472,615]){
    c.beginPath();c.moveTo(x,0);c.lineTo(x+36,0)
    c.lineTo(x-46,215);c.lineTo(x-82,215);c.fillStyle='#d9eafa0b';c.fill()
  }
  // Glass bakery case and two window cards.
  rect(0,216,448,168,'#4e392b')
  for(let j=0;j<3;j++){
    const y=263+j*53
    for(let i=0;i<13;i++){
      const x=i*35+16
      dot(x,y-13,9+rand()*6,j===0?'#f7d984':'#c37c3d')
      rect(x-9,y-17,16,3,'#fff2d788');rect(x-5,y-3,12,5,'#fff1d1')
    }
    rect(0,y+2,448,5,'#261919');rect(0,y+7,448,3,'#ffd791')
  }
  for(const i of [0,1]){
    const x=448+160*i
    rect(x,216,160,168,i?'#f6dfb3':'#1c594a')
    text(i?'FRESH BREAD':'ICED LATTE',x+80,245,136,19,i?'#553225':'#ffffda')
    if(i){
      for(let k=0;k<5;k++)dot(x+37+k*20,322-Math.sin(k*Math.PI/4)*16,19,k%2?'#b15f30':'#cf8445')
    }else{
      rect(x+52,279,56,77,'#ddb47b');rect(x+52,279,56,20,'#6e3d23')
      rect(x+46,275,68,8,'#f5efda');rect(x+63,262,5,27,'#fffbe1')
      dot(x+80,322,16,'#194534')
    }
  }
  for(const [i,f] of rows.entries()){
    const t=top+i*row,star=f.badge==='★'
    const ink=hex(f.ink),accent=hex(f.accent)
    rect(0,t,672,row,hex(f.body))
    c.shadowColor='#0009';c.shadowBlur=5;c.shadowOffsetY=4
    if(f.title==='MEGA MGC COFFEE'){
      text('MEGA',141,t+42,210,59,ink,900)
      text('MGC',325,t+42,131,48,accent,920)
      text('COFFEE',522,t+42,246,59,ink,900)
    }else if(f.title==='DUNKIN’ DONUTS'){
      text('DUNKIN’',195,t+52,269,59,ink,890)
      text('DONUTS',477,t+52,274,59,'#ff6db4',890)
    }else if(f.title==='A TWOSOME PLACE'){
      text('A T W O S O M E  P L A C E',264,t+49,449,43,ink,650)
    }else text(f.title,f.detail?267:336,t+51,f.detail?458:526,star?68:56,ink,star?920:780)
    c.shadowBlur=0;c.shadowOffsetY=0
    if(f.title==='MEGA MGC COFFEE')text(f.detail,341,t+79,235,15,ink,620)
    else if(f.detail)text(f.detail,561,t+53,108,18,ink,620)
    rect(672,t,96,row,accent)
    dot(720,t+48,44,accent);dot(720,t+48,40,'#ffffee');dot(720,t+48,37,accent)
    if(star){
      text('★',720,t+23,25,18,'#fff',900)
      dot(720,t+46,12,'#fff')
      c.strokeStyle='#fff';c.lineWidth=3
      for(const side of [-1,1])for(let k=0;k<3;k++){
        const x=720+side*(13+5*k)
        c.beginPath();c.moveTo(x,t+33)
        c.bezierCurveTo(x+side*10,t+46,x-side*5,t+52,x+side*1.5,t+68-k*2);c.stroke()
      }
      rect(711,t+62,18,3,'#fff');rect(710,t+70,20,3,'#fff')
    }else text(f.badge,720,t+49,68,49,f.accent===0xffce12?'#342821':'#ffffec')
  }
}

const blade=new T.CylinderGeometry(.5,.5,1,24)
const plane=new T.PlaneGeometry()

// One dynamically sized atlas and one extra draw per occupied city batch.
// OSM observations identify tenants only. Floor heights, displays and shop
// depth are estimates constrained by the host building and passing traffic.
export class CafeFronts{
  private rows:Finish[]=[]
  private xyz:number[]=[]
  private uv:number[]=[]
  private rgb:number[]=[]
  private idx:number[]=[]
  private mesh?:T.Mesh<T.BufferGeometry,T.MeshBasicMaterial>

  add(b:Batch,s:Site,ceiling:number,land:SeoulLand,mode:LightMode){
    const {x,z,width:w,angle}=s,dx=Math.cos(angle),dz=Math.sin(angle)
    if(!s.name||w<4.6||land.water(x,z)||land.onTrack(x,z,w+1,4,angle))return false
    const X=(u:number,v:number)=>x+dx*u-dz*v,Z=(u:number,v:number)=>z+dz*u+dx*v
    const grades:number[]=[]
    for(const u of [-w*.5,0,w*.5]){
      if(onStreet(b.kit,X(u,1.86),Z(u,1.86),.12))return false
      for(const v of [0,1.86])grades.push(pavement(land,X(u,v),Z(u,v)))
    }
    const high=Math.max(...grades),low=Math.min(...grades),y=high+.11
    const h=Math.min(ceiling-y,(s.floors??1)>1?3.8:4.1)
    if(high-low>.58||h<2.8)return false

    const f=finish(s),star=f.badge==='★',bread=s.kind==='bakery'||f.badge==='PB'||f.badge==='TLJ'
    const takeout=['MEGA MGC COFFEE','COMPOSE COFFEE','빽다방','theVenti COFFEE'].includes(f.title)
    const half=w/2,band=Math.max(.68,Math.min(1,h*.227)),lintel=h-band
    const doorSide=(Math.floor(x+z)&1)?1:-1
    const door=w*doorSide*(takeout?.225:.156),opening=takeout?1.09:1.56
    const frame=star?0x212525:bread?f.body:0x343638
    let i=this.rows.findIndex(r=>r.title===f.title&&r.body===f.body)
    if(i===-1)i=this.rows.push(f)-1
    const strip=top+i*row
    const box=(key:string,u:number,v:number,t:number,width:number,depth:number,height:number,color:number)=>
      b.block(key,X(u,v),y+t,Z(u,v),width,height,depth,color,-angle)
    const panel=(u:number,v:number,t:number,width:number,height:number,patch:Patch,
      brightness=1,turn=0,round=false)=>{
      const start=this.xyz.length/3,e=Math.cos(angle+turn),g=Math.sin(angle+turn)
      const [sx,sy,sw,sh]=patch
      const vertex=(a:number,q:number)=>{
        this.xyz.push(X(u,v)+e*width*a,y+t+height*q,Z(u,v)+g*width*a)
        this.uv.push((sx+sw*.5+a*(sw-3))/sheetWidth,sy+sh*.5-q*(sh-3))
        this.rgb.push(brightness,brightness,brightness)
      }
      if(round){
        vertex(0,0)
        for(let j=0;j<24;j++){
          const r=j*Math.PI/12
          vertex(.5*Math.cos(r),.5*Math.sin(r))
          this.idx.push(start,start+j+1,start+1+(j+1)%24)
        }
      }else{
        vertex(-.5,-.5);vertex(.5,-.5);vertex(-.5,.5);vertex(.5,.5)
        this.idx.push(start,start+1,start+2,start+1,start+3,start+2)
      }
    }
    const light=mode==='night'?1.49:mode==='dusk'?1.15:.86
    const depth=y-low+.1
    box('base',0,.734,-depth*.5,w,1.476,depth,0x98978e)
    box('base',0,.5,.035,w,1,.07,0xbeb1a2)
    if(star||bread){
      const divider=star?.32:.62
      const bar=divider*w,display=w-bar
      panel(-display*.5,.048,lintel*.5,bar,lintel,star?[242,2,285,212]:[0,4,524,209],light*.87)
      panel(bar*.5,.048,lintel*.5,display,lintel,[530,1,234,213],light*(star?.61:1))
      box('base',bar-half,.105,lintel*.5,.129,.21,lintel,frame)
    }else panel(0,.048,lintel*.5,w-.14,lintel,takeout?[161,37,437,178]:[0,0,768,216],light*.94)
    for(const side of [-1,1]){
      const edge=door+side*opening*.5,span=half-side*edge-.18,mid=edge+side*span*.5
      box('base',side*(half-.09),.49,lintel*.5,.18,.98,lintel,frame)
      box('base',edge,.884,lintel*.5,.07,.116,lintel,frame)
      const panes=Math.ceil(span/(star?1.7:1.36))
      for(let j=1;j<panes;j++)box('base',edge+side*j*span/panes,.9,lintel*.5,.055,.093,lintel,frame)
      const counter=takeout&&side!==doorSide
      if(counter||bread){
        box('base',mid,.49,.46,span-.08,.6,.92,counter?f.accent:0xb47747)
        if(bread)panel(mid,.799,.62,span-.12,.92,[0,216,448,168],light)
        box('paint',mid,.63,.95,span-.05,.78,.066,0xaa8963)
        if(counter){
          box('base',edge+side*.5,.82,1.237,.308,.161,.497,frame)
          box('light',edge+side*.5,.908,1.278,.253,.018,.312,0xfff9cf)
        }
      }else if(span>1){
        box('base',mid,.574,.76,span-.14,.41,.086,0x926340)
        for(const o of [-1,1]){
          box('base',mid+o*span*.32,.55,.39,.061,.08,.74,frame)
          box('base',mid+o*span*.29,.792,.52,.394,.108,.52,0x5e412b)
        }
      }
      const paneH=counter?.81:lintel
      box('glass',mid,.863,lintel-paneH*.5,span,.015,paneH,star?0x60939b:0x9bbcc7)
      box('paint',mid,.937,counter?.92:.128,span,.12,.147,frame)
      box('base',mid,.923,lintel-.35,span,.08,.054,frame)
      if(side===doorSide&&span>.85)
        panel(mid,.963,star?1.44:1.12,.735,.79,[bread||f.title==='A TWOSOME PLACE'?608:448,216,160,168],light*.91)
      box('steel',door+side*.116,.893,1.08,.032,.052,.672,0xd4d1c8)
      box('paint',door+side*opening*.244,.838,1.34,opening*.41,.019,.046,f.accent)
    }
    box('glass',door,.791,lintel*.5,opening-.045,.022,lintel,0x98b7b8)
    box('base',door,.817,lintel*.5,.052,.082,lintel,frame)
    box('base',door,.821,.106,opening,.077,.128,frame)
    box('base',0,.54,h-band*.5,w,1.08,band,f.body)
    // Keep the aspect of the wordmark on a wide bay. Carry the blank
    // painted ends out to the edge, using the same illuminated surface.
    const lettering=Math.min(w-.04,band*(star?8.7:9.62))
    const margin=(w-.04-lettering)*.5
    panel(0,1.092,h-band*.5,lettering,band-.03,[0,strip,672,row],light)
    if(margin>.003)for(const side of [-1,1])
      panel(side*(lettering+margin)*.5,1.092,h-band*.5,margin,band-.03,[3,strip,8,row],light)
    box('paint',0,1.096,h-.025,w,.08,.049,frame)
    if(star){
      box('steel',0,1.04,lintel-.043,w,.47,.089,frame)
      for(const o of [-1,0,1]){
        const u=-doorSide*w*(.21+o*.14)
        box('base',u,.492,lintel-.34,.019,.019,.67,frame)
        box('paint',u,.492,lintel-.71,.24,.236,.15,0xb28347)
        box('light',u,.492,lintel-.786,.212,.203,.023,0xffd9a3)
      }
      // A separate disk on the glass reads from the train when the blade
      // is nearly edge-on. Keep it clear of the entrance and window card.
      const emblem=Math.min(.64,band*.77)
      panel(-doorSide*w*.33,.963,lintel-.74,emblem,emblem,[672,strip,96,row],light,0,true)
    }else{
      const count=f.title==='A TWOSOME PLACE'?3:1
      for(let j=0;j<count;j++){
        const u=w*((j+.5)/count-.5)
        box('base',u,1.216,lintel-.038,w/count-.11,.52,.111,f.accent)
        box('base',u,1.452,lintel-.168,w/count-.11,.055,.164,f.accent)
      }
    }
    box('light',0,1.153,lintel-.105,w-.32,.062,.021,0xffe3ae)
    const sign=-doorSide*(half-.29),elevation=h-band*.51
    const radius=Math.min(.347,band*.43)
    box('steel',sign,1.227,elevation,.083,.31,.125,frame)
    const matrix=new T.Matrix4().makeRotationY(-angle).multiply(new T.Matrix4().makeRotationZ(Math.PI/2))
    matrix.scale(new T.Vector3(radius*2,.13,radius*2)).setPosition(X(sign,1.49),y+elevation,Z(sign,1.49))
    b.add(blade,'base',matrix,f.accent)
    for(const side of [-1,1])
      panel(sign+.069*side,1.49,elevation,radius*1.98,radius*1.98,[672,strip,96,row],light,-side*Math.PI*.5,true)
    if(mode!=='day'&&b.kit.has('shadow')){
      const key='Cafe glow '+mode
      if(!b.kit.has(key))b.kit.set(key,new T.MeshBasicMaterial({map:b.kit.material('shadow').map,
        transparent:true,opacity:mode==='night'?.28:.12,depthWrite:false,blending:T.AdditiveBlending}))
      const grade=(u:number,v:number)=>pavement(land,X(u,v),Z(u,v))
      b.add(plane,key,new T.Matrix4().set(dx*w,dz*4,0,X(0,1.62),
        grade(half,1.62)-grade(-half,1.62),grade(0,-.38)-grade(0,3.62),1,grade(0,1.62)+.045,
        dz*w,-dx*4,0,Z(0,1.62),0,0,0,1),0xffcc84)
    }
    return true
  }
  finish(b:Batch){
    if(!this.idx.length)return
    const g=new T.BufferGeometry(),height=top+this.rows.length*row
    for(let i=1;i<this.uv.length;i+=2)this.uv[i]=1-this.uv[i]/height
    g.setAttribute('position',new T.Float32BufferAttribute(this.xyz,3))
    g.setAttribute('uv',new T.Float32BufferAttribute(this.uv,2))
    g.setAttribute('color',new T.Float32BufferAttribute(this.rgb,3))
    g.setIndex(this.idx);g.computeBoundingSphere()
    // The 448 × 64 wordmark remains sharp even at the nearest curb while
    // keeping a one-tenant tile to 512 × 320 pixels, including the interior.
    const scale=2/3
    const map=typeof document==='undefined'?null:canvasMap(sheetWidth*scale,height*scale,c=>{
      c.scale(scale,scale)
      graphics(c,this.rows)
    })
    this.mesh=new T.Mesh(g,new T.MeshBasicMaterial({map,vertexColors:true}))
    this.mesh.name='Korean café signs and interiors'
    b.group.add(this.mesh)
    this.xyz=[];this.uv=[];this.rgb=[];this.idx=[];this.rows=[]
  }
  dispose(){
    if(!this.mesh)return
    this.mesh.removeFromParent()
    this.mesh.material.map?.dispose()
    this.mesh.material.dispose()
    this.mesh.geometry.dispose()
    this.mesh=undefined
  }
}
