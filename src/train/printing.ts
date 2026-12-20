import {cabIndicators,cabLamps,annunciator,digitalRepeater,metroDesk,metroTgis,metroSpeed,pressureGauge,arcSpeed,cabTime} from './metro-display.ts'
import {brakeKey,brakeMatrix,changeoverAlert,changeoverKey,changeoverStrip,switchRegion} from './metro-display.ts'
import type {BrakeBlend} from '../seoul/brake-blend.ts'
import type {ChangeoverState} from '../seoul/changeover.ts'
import type {CabDisplay} from '../seoul/dispatch.ts'
import { CanvasTexture, LinearFilter, SRGBColorSpace } from 'three'
import {displayCode,displayLine,displayText,drawMark,drawOperator} from '../identity.ts'
import {signText} from '../seoul/ko.ts'
import {lineFiveCar} from './line5.ts'
import {campaign,passenger,passengerPage,korailLed,gangwayLed,gangwayBoard} from './lcd.ts'
import {passengerSigns,lineNineDoor} from './carriage-signs.ts'
import {atlasHeight,stripHeight,stripMap,systemMap} from './carriage-map.ts'
import type {Network} from '../lines.ts'
import {stock} from '../seoul/stock.ts'
import {isEnglish,isKorean,place,serviceType,tr} from '../i18n.ts'
import {airportCar,airportCars,airportLead,lineTwoReverse,metroCar,rearNumber,type TrainSpec} from './fleet.ts'
import {decals as lineTwoDecals} from './photo/K2.ts'
import {airportDisplay} from './airport-display.ts'
import type { Rect } from './geometry'

export interface StopLabel {name:string, code:string, en:string, d?:number, transfers?:readonly string[]}
export interface RunLabels {network?:Network, vehicle?:string, calls?:readonly StopLabel[], type?:string, lowDetail?:boolean, clock?:()=>number}
type Ctx=CanvasRenderingContext2D
type Region=[number,number,number,number]

const A:Record<string,Region>={
  // AREX uses a door LCD, leaving the strip row for the two static posters.
  strip:[0,3328,2048,stripHeight],airportChart:[0,3328,792,396],airportMap:[792,3328,1256,396],
  lean:[0,3724,264,264],maternity:[264,3724,264,264],maternityFloor:[528,3724,264,264],
  accessBar:[792,3724,590,130],korail:[1382,3724,544,130],metroStrip:[792,3854,1256,242],
  destination:[0,0,768,192], service:[768,0,256,192], number:[1024,0,480,192], emblem:[1504,0,192,192], line:[1696,0,352,192],
  operator:[896,384,384,128],
  doornote:[0,192,256,320], map:[256,192,640,320], access:[896,192,384,192], call:[1280,192,224,320],
  caution:[1504,192,64,320], label:[1568,192,480,192],tailNumber:[1568,384,480,128],
  ad0:[0,512,1024,512],ad1:[1024,512,1024,512],ad2:[0,1024,1024,512],ad3:[1024,1024,1024,512],
  ad4:[0,1536,1024,512],ad5:[1024,1536,1024,512],ad6:[0,2048,1024,512],ad7:[1024,2048,1024,512],
  setNumber:[1024,1024,236,320],cabNumber:[1260,1024,788,512],
  cabStrip:[0,2560,1024,256],status:[1024,2560,512,256],staff:[1536,2560,512,256],
  runSheet:[0,2816,400,512], turnLabel:[400,2816,520,88], buttonLabel:[400,2904,520,92],
  lockLabel:[400,2996,520,104], register:[400,3100,520,228],
  notch:[920,2816,144,512], safety:[1064,2816,560,160], key:[1064,2976,560,160],
  driver:[1064,3136,560,192], doorLabel:[1624,2816,424,224], breakers:[1624,3040,424,288]
}
for(let i=0;i<8;i++)A['woojin'+i]=[1024+i%4*256,1024+Math.floor(i/4)*256,256,256]
// Line 9 uses LCDs over its doors, leaving the metroStrip area free.
for(let i=0;i<8;i++)A['door9_'+(i+1)]=[792+i%4*314,3854+Math.floor(i/4)*121,314,105]
for(let i=0;i<6;i++)A['switch'+i]=[1024+i%3*170,2560+Math.floor(i/3)*128,170,128]
const D:Record<string,Region>={speed:[0,0,512,340], consist:[512,0,512,340],travel:[0,340,1024,288],
  doorLcd:[0,340,512,288],doorAd:[512,340,512,288],doorAd5:[512,340,512,224],endLed5:[512,564,512,64],
  speedReadout:[1024,214,128,60],car:[1024,0,128,94],hotline:[1024,94,128,34],carLabel:[1024,128,128,64]}
// On 223 the map is above the windows and the doors have LCDs. Reuse
// the KORAIL metroStrip area for the small prints on the inter-car wall.
const airportLabels:Record<string,Region>={
  maker:[792,3854,222,124],controller:[792,3978,222,118],
  cctv:[1014,3854,281,176],panto:[1014,4030,184,66],
  intercom:[1295,3854,285,242],extinguisher:[1580,3854,305,242],
  priorityFloor:[1885,3854,163,242]
}
for(let i=0;i<6;i++)D['indicator'+i]=[1024+21*i,192,21,22]
for(let i=0;i<3;i++)D['dial'+i]=[1024,274+i*118,118,118]
D.changeover=[D.consist[0]+switchRegion[0],D.consist[1]+switchRegion[1],switchRegion[2],switchRegion[3]]
const rects=(regions:Record<string,Region>,width:number,height:number)=>{
  const output:Record<string,Rect>={}
  for(const [key,[x,y,w,h]] of Object.entries(regions)){
    const pad=key==='number'||key==='tailNumber'?16:key==='destination'?7:/^ad\d$/.test(key)?5:2
    output[key]=[(x+pad)/width,(y+pad)/height,(w-pad*2)/width,(h-pad*2)/height]
  }
  return output
}
export const placard=rects(A,2048,atlasHeight)
export const airportPlacard=rects(airportLabels,2048,atlasHeight)
export const screen=rects(D,1152,628)
const cHex=(n:number)=>'#'+n.toString(16).padStart(6,'0')
function sheet(width:number,height:number,scale=1) {
  const canvas=document.createElement('canvas')
  canvas.width=width*scale
  canvas.height=height*scale
  const ctx=canvas.getContext('2d',{alpha:false})!
  ctx.scale(scale,scale)
  const texture=new CanvasTexture(canvas)
  texture.colorSpace=SRGBColorSpace
  texture.anisotropy=4
  return {ctx,texture}
}
function draw(c:Ctx,region:Region,bg:string,paint:(w:number,h:number)=>void){
  const [x,y,w,h]=region
  c.save()
  c.translate(x,y);c.beginPath();c.rect(0,0,w,h);c.clip()
  c.fillStyle=bg;c.fillRect(0,0,w,h)
  c.textAlign='center';c.textBaseline='middle';c.lineJoin='round'
  paint(w,h)
  c.restore()
}
function text(c:Ctx,s:string,x:number,y:number,size:number,ink='#fff',weight=700,width?:number) {
  c.fillStyle=ink
  c.font=weight+' '+size+'px "Bahnschrift", "Inter Variable", "Noto Sans JP Variable", "Noto Sans JP", "Meiryo", sans-serif'
  c.fillText(isKorean()?signText(s):s,x,y,width)
}
// The English lettering has to fit the same physical panels. Use a real
// condensed face for narrow cells, keeping long station names complete.
function legend(c:Ctx,s:string,x:number,y:number,size:number,ink:string,width:number){
  c.fillStyle=ink
  c.font='600 '+size+'px "Barlow Condensed", "Inter Variable", sans-serif'
  const measured=c.measureText(s).width
  if(measured>width)c.font='600 '+Math.max(size*.72,Math.floor(size*width/measured))+'px "Barlow Condensed", "Inter Variable", sans-serif'
  c.fillText(isKorean()?signText(s):s,x,y,width)
}
function block(c:Ctx,x:number,y:number,w:number,h:number,color:string,r=0) {
  c.fillStyle=color;c.beginPath()
  if(r)c.roundRect(x,y,w,h,r)
  else c.rect(x,y,w,h)
  c.fill()
}
function stroke(c:Ctx,color:string,width:number,...pts:[number,number][]) {
  c.strokeStyle=color;c.lineWidth=width;c.beginPath()
  pts.forEach(([x,y],i)=>i===0?c.moveTo(x,y):c.lineTo(x,y))
  c.stroke()
}
function circle(c:Ctx,x:number,y:number,r:number,color:string) {
  c.fillStyle=color;c.beginPath();c.arc(x,y,r,0,Math.PI*2);c.fill()
}
function badge(c:Ctx,code:string,x:number,y:number,r:number,color:string,led=false){
  drawMark(c,code,x,y,r,color,led)
}
function matrix(c:Ctx,w:number,h:number){
  c.fillStyle='rgba(0,0,0,.46)'
  for(let i=0;i<h;i+=5)c.fillRect(0,i,w,1.2)
  for(let i=0;i<w;i+=5)c.fillRect(i,0,1.1,h)
}
function metroMark(c:Ctx,x:number,y:number,r:number,bg:string,fg:string){
  circle(c,x,y,r,bg)
  c.save()
  c.translate(x,y);c.scale(r,r);c.transform(1,0,-.32,1,0,0)
  c.strokeStyle=fg;c.lineWidth=.22;c.beginPath()
  c.moveTo(.88,-.46);c.lineTo(-.26,-.46)
  c.bezierCurveTo(-.65,-.46,-.65,0,-.26,0)
  c.lineTo(.26,0);c.bezierCurveTo(.65,0,.65,.46,.26,.46);c.lineTo(-.88,.46)
  c.stroke();c.restore()
}
const amber='#ff9a30',redLed='#ff4936',greenLed='#c5ee8e'
const ledColors:Record<string,[string,string]>={
  K3:['#ff6134','#ff6134'],K4:[greenLed,'#ffce58'],K6:[amber,amber],K7:[amber,amber],
  K8:[amber,amber],K9:[amber,amber],Ka:['#fff','#fff'],Kb:[amber,amber],
  Kc:[amber,amber],Kd:[redLed,greenLed],KeX:[greenLed,greenLed],Kf:[amber,amber],
  Kg:[redLed,redLed],Kh:[amber,amber],Ki:[amber,redLed],Kl:[amber,amber],
  Km:[amber,amber],Ko:[redLed,'#ffdf48'],Kp:[amber,redLed]
}
function exteriorIdentity(c:Ctx,spec:TrainSpec,destination:string,service:string,express:boolean){
  const code=spec.code,colors=ledColors[code]
  if(!colors)return
  const digits=service.replace(/\D/g,'').slice(-4)
  const train=digits.length>=3&&service!==spec.number?digits.padStart(4,'0'):code==='Kl'?'0606':''
  const dark=/^K[acdi]$/.test(code)||code==='KeX'
  const plate=code==='KeX'?'#bfc1c5':dark?'#fafafa':code==='Ko'?'#121823':'#11151b'
  for(const [key,id] of [['number',spec.number],['tailNumber',rearNumber(spec)]]){
    draw(c,A[key],plate,(w,h)=>{
      if(code==='K9')c.transform(1,0,-.16,1,.08*h,0)
      if(code==='KeX'&&key==='tailNumber'){c.translate(-.05*w,0);c.scale(1.1,1)}
      // These models use the same geometry at each end. Match the front
      // letter width even though the rear slot has only 96 drawable rows.
      const stretch=/^K[glmp]$/.test(code)&&key==='tailNumber'?5/3:1
      if(stretch!==1){c.translate(w*(1-stretch)/2,0);c.scale(stretch,1)}
      text(c,id,w/2,h*.53,(h-32)*.95,dark?'#101827':'#ffffff',740,(w-44)/stretch)
    })
  }
  draw(c,A.destination,'#080d14',(w,h)=>{
    if((code==='K3'||code==='K4')&&train){
      text(c,destination,242,98,131,colors[0],680,455)
      text(c,train,622,98,110,colors[1],590,249)
    }else text(c,code==='Kl'?train:destination,w/2,98,146,colors[0],700,w-48)
    matrix(c,w,h)
  })
  draw(c,A.service,'#080d14',(w,h)=>{
    text(c,code==='K9'?express?'급행':'일반':train,w/2,100,131,colors[1],650,w-18)
    matrix(c,w,h)
  })
  if(/^K[34678]$/.test(code)){
    draw(c,A.emblem,'#080d14',()=>{
      if(code==='K4'){
        c.scale(.25,1)
        text(c,'Seoul',162,105,128,'#fff',740,285)
        metroMark(c,376,96,72,'#fff','#10131c')
        text(c,'Metro',604,105,128,'#fff',740,288)
      }else metroMark(c,96,96,82,'#fff','#10131c')
    })
    draw(c,A.operator,'#fff',()=>{
      metroMark(c,65,64,53,'#173e99','#fff')
      text(c,'서울교통공사',248,50,42,'#233354',750,233)
      text(c,'Seoul Metro',248,94,29,'#233354',630,229)
    })
  }
  if(code==='K9')draw(c,A.operator,'#050809',()=>{
    c.transform(1,0,-.19,1,13,0);text(c,'METRO 9',192,69,114,'#fff',800,352)
  })
  if(code==='KeX'){
    draw(c,A.operator,'#101419',()=>{
      c.fillStyle='#fafbf8';c.beginPath();c.ellipse(192,64,180,61,-.04,0,Math.PI*2);c.fill()
      c.transform(1,0,-.21,1,14,0)
      c.fillStyle='#0978bd';c.beginPath();c.moveTo(38,72)
      c.quadraticCurveTo(53,39,123,29);c.quadraticCurveTo(93,50,109,95)
      c.quadraticCurveTo(42,89,38,72);c.fill()
      text(c,'A R E X',218,69,75,'#142d70',800,197)
    })
    draw(c,A.service,'#0754ba',()=>{
      c.scale(.25,1)
      c.fillStyle='#fff';c.beginPath();c.moveTo(17,73)
      c.quadraticCurveTo(29,32,153,20);c.quadraticCurveTo(96,52,130,119)
      c.quadraticCurveTo(22,110,17,73);c.fill()
      text(c,'A’REX',279,85,111,'#fff',800,261)
      text(c,'Airport Express',280,155,34,'#fff',680,262)
      text(c,'EXPRESS',725,102,176,'#ffcf57',840,555)
    })
  }
  if(code==='Kg'){
    for(const key of ['emblem','operator'])draw(c,A[key],'#fff',(w,h)=>{
      c.transform(1,0,-.2,1,h*.1,0)
      text(c,'DX',key==='emblem'?96:94,h*.54,h*.88,'#d71937',900,170)
      if(key==='operator')text(c,'LINE',275,72,85,'#313d47',800,w-209)
    })
  }
  if(code==='Ko')draw(c,A.emblem,'#56a5de',()=>{
    c.translate(96,96);c.rotate(-Math.PI/2);c.scale(.25,1);c.transform(1,0,-.2,1,0,0)
    text(c,'GTX-A',0,6,163,'#ffffff',850,700)
  })
  if(/^K[cdfhi]$/.test(code)){
    for(const key of ['operator','emblem']){
      const side=key==='operator'
      draw(c,A[key],side?'#fff':code==='Ki'?'#555864':'#08090a',(w,h)=>{
        const fg=side?'#10469a':'#f7f5ed'
        c.scale(w/384,h/128);c.transform(1,0,-.17,1,12,0)
        text(c,'KORAIL',192,68,104,fg,900,352)
        c.strokeStyle=fg;c.lineWidth=5;c.beginPath();c.ellipse(124,64,44,36,-.37,0,Math.PI*2);c.stroke()
      })
    }
  }
}
const linePalette:Record<string,string>={G:'#ff9c19',M:'#ea1634',H:'#a5b6c6',T:'#009bd7',C:'#00a870',Y:'#c8a556',F:'#9e5b30',Z:'#8f77b8',N:'#00a6a0',A:'#e85a65',I:'#1681c8',S:'#75b73d',E:'#c42e6c'}
for(const [code,row] of Object.entries(stock))linePalette[code]=row[2]
linePalette.KeX=stock.Ke[2]
const adsPath='./art/car-ads.png'
let ads:HTMLImageElement|undefined
let adsReady:Promise<void>|undefined

/** The world loader and the atlas share one decoded source. A camera cut or a
 * recording can therefore use the complete printed cards on its first frame. */
export function preloadTrainAds():Promise<void>{
  if(!adsReady){
    const art=new Image()
    art.src=adsPath
    adsReady=art.decode().then(()=>{
      if(art.naturalWidth!==2048||art.naturalHeight!==2048) throw Error('Expected a 2 × 4 train advertising sheet')
      ads=art
    }).catch(error=>{adsReady=undefined;throw error})
  }
  return adsReady
}
function carriageAds(ctx:Ctx,texture:CanvasTexture){
  const paint=(art:HTMLImageElement)=>{
    ctx.drawImage(art,0,512,2048,2048)
    texture.needsUpdate=true
  }
  if(ads){ paint(ads); return }
  let released=false
  texture.addEventListener('dispose',()=>{released=true})
  void preloadTrainAds().then(()=>{if(!released&&ads)paint(ads)}).catch(error=>console.warn(error))
}
function decals(spec:TrainSpec,destination:string,service:string,stops:readonly StopLabel[],run:RunLabels|undefined,code:string) {
  const {ctx:c,texture}=sheet(2048,atlasHeight,run?.lowDetail?.5:1)
  const st=stops.find(s=>s.name===destination)
  const line=linePalette[spec.code], route=displayLine(code), name=route.name
  const generic=!ledColors[spec.code]&&!['K2','K5','Ke'].includes(spec.code)
  if(generic)draw(c,A.destination,'#070b11',(w,h)=>{
    const old=spec.code==='S'
    if(spec.code==='K1'){
      text(c,destination,384,94,147,spec.number==='5111'?'#ff4737':'#b5ff9b',750,695);matrix(c,w,h)
      return
    }
    badge(c,st?.code||code,99,96,78,line,true)
    text(c,destination,464,st?.en?70:99,103,old?'#ff6331':'#fff9e2',650,540)
    if(st?.en)text(c,st.en.toUpperCase(),465,155,41,'#e1eaf7',530,515)
    matrix(c,w,h)
  })
  if(generic)draw(c,A.service,'#080d14',(w,h)=>{
    if(spec.code==='K1'){
      const digits=service.replace(/\D/g,'').slice(-4)
      text(c,digits.length>=3&&digits!==spec.number.slice(-4)?digits:'0107',128,99,111,'#c5ee8e',600,232)
      matrix(c,w,h);return
    }
    const id=displayText(service).replace(/\s/g,'').split(/[-／]/).at(-1)?.slice(-6)||'01'
    text(c,id,128,103,107,spec.code==='S'?'#ff572a':'#f1f3ff',540,227); matrix(c,w,h)
  })
  const historic=spec.code==='K1'&&['5111','311047'].includes(spec.number)
  if(generic)draw(c,A.number,historic?'#ffffff':spec.code==='K1'?'#030303':spec.code==='G'?cHex(spec.body):'#192329',()=>{
    text(c,spec.number,241,107,139,historic||spec.code==='G'?'#141516':'#eeeedd',700,433)
  })
  draw(c,A.emblem,'#f2f5f2',()=>{
    drawOperator(c,code,96,96,92)
  })
  draw(c,A.operator,'#f8faf7',()=>{
    drawOperator(c,code,65,64,55)
    text(c,route.operator,248,47,39,'#172732',800,235)
    text(c,route.operatorEn,248,91,21,'#344651',600,235)
  })
  if(spec.code==='K2')lineTwoDecals(c,spec,destination,service,code,run?.calls??stops)
  else exteriorIdentity(c,spec,destination,service,code==='K9X'||run?.type==='급행')
  if(spec.code==='Ke'){
    // Reuse the generic exterior regions, leaving all eight ad slots intact.
    for(const [key,id] of [['number',spec.number],['service',airportCar(spec.number,5)]] as const){
      draw(c,A[key],'#04080e',(w,h)=>text(c,id,w/2,h*.54,142,'#f6f7fc',750,w-40))
    }
    draw(c,A.destination,'#091315',(w,h)=>{
      // Unscheduled services pass a cab number in place of the A-prefixed run.
      const train=service.match(/^A(\d{4})$/)?.[1]
      text(c,destination,train?262:w/2,99,126,'#e3f895',670,train?469:665)
      if(train)text(c,train,638,99,109,'#e3f895',560,202)
      matrix(c,w,h)
    })
    for(const key of ['operator','emblem']){
      const front=key==='operator'
      draw(c,A[key],front?'#081117':'#fff',(w,h)=>{
        c.scale(w/384,h/128)
        c.fillStyle=front?'#f9fbff':'#0389d4'
        c.beginPath()
        c.moveTo(8,83);c.quadraticCurveTo(29,37,150,19)
        c.quadraticCurveTo(94,43,103,103);c.quadraticCurveTo(39,106,8,83);c.fill()
        c.transform(1,0,-.21,1,14,0)
        text(c,'A R E X',242,73,86,front?'#f9fbff':'#142d70',800,263)
        stroke(c,front?'#f9fbff':'#f29736',5,[166,22],[178,33],[193,12])
      })
    }
  }
  if(spec.code==='K5'){
    for(const [key,index] of [['number',0],['service',7]] as const){
      draw(c,A[key],'#10141a',(w,h)=>text(c,lineFiveCar(spec.number,index),w/2,h*.53,h*.83,'#f5f6f5',620,w*.94))
    }
    draw(c,A.destination,'#0c171d',(w,h)=>{
      const id=service.replace(/\D/g,'')
      const train=id.length===4&&!['5001','5101'].includes(id)?id:''
      if(train)text(c,train,111,96,87,'#f2ba6c',560,195)
      text(c,destination,train?481:384,97,131,'#dfedcd',640,train?507:715)
      matrix(c,w,h)
    })
    draw(c,A.emblem,'#12161a',()=>{
      circle(c,96,96,83,'#e4e5e6')
      circle(c,96,96,70,'#262d36')
      text(c,'S',96,102,139,'#f5f5f5',840,113)
    })
    draw(c,A.operator,'#f5f5f2',()=>{
      text(c,'서울교통공사',192,49,56,'#283a53',780,367)
      text(c,'Seoul Metro',192,97,29,'#364754',600,310)
    })
  }
  if(spec.code==='Kj'){
    draw(c,A.operator,'#eeefed',()=>text(c,'U LINE',192,69,114,'#144079',790,362))
    for(const [label,key] of [[spec.number,'number'],[rearNumber(spec),'service']]){
      draw(c,A[key],'#fff',(w,h)=>text(c,label,w/2,h/2,172,'#15171a',850,w*.92))
    }
  }
  if(spec.code==='Kn'){
    draw(c,A.operator,'#080b11',(w,h)=>text(c,'신 림 선',w/2,h/2,111,'#ffaf31',690,w*.95))
    for(const [label,key] of [[spec.number,'number'],[rearNumber(spec),'tailNumber']]){
      draw(c,A[key],'#080b11',(w,h)=>{
        c.scale(1,h/192)
        text(c,label,w/2,96,143,'#a7daff',660,w*.94)
      })
    }
  }
  if(spec.code==='Kk'){
    draw(c,A.operator,'#fff',(w,h)=>text(c,'Yongin EverLine',w/2,h/2,99,'#5baf36',580,w*.9))
    draw(c,A.number,'#030404',(w,h)=>text(c,spec.number,w/2,h/2,177,'#fff',730,423))
    draw(c,A.service,'#fff',(w,h)=>text(c,spec.number,w/2,h/2,163,'#131619',730,233))
  }
  if(spec.code==='K1'){
    // Exterior print is needed on distant trains as well as the driver's car.
    const wordmark=(id:string,bg:string,fg:string)=>draw(c,A[id],bg,(w,h)=>{
      c.translate(w/2,h/2);c.transform(1,0,-.18,1,0,0)
      text(c,'KORAIL',0,18,375,fg,900,w*.94)
      c.strokeStyle=fg;c.lineWidth=18;c.beginPath();c.ellipse(-193,14,177,143,-.36,0,Math.PI*2);c.stroke()
    })
    wordmark('ad7','#eeeeec','#10469a')
    wordmark('ad4','#08090a','#f7f5ed')
    draw(c,A.setNumber,'#030404',(w,h)=>text(c,spec.number.slice(-2),w/2,h/2,256,'#fff',750,215))
    draw(c,A.tailNumber,historic?'#fff':'#030303',(w,h)=>{
      // Preserve the original 236 × 192 plate proportions inside the UV inset.
      c.translate(16,16);c.scale((w-32)/204,(h-32)/160)
      text(c,rearNumber(spec),102,91,139,historic?'#141516':'#eeeedd',700,199)
    })
    draw(c,A.cabNumber,'#e3e4dc',(w,h)=>text(c,spec.number,w/2,h/2,304,'#17191d',650,w*.88))
  }
  if(run?.lowDetail)return {texture,repaintCab:()=>{}}
  draw(c,A.line,'#f9fafa',()=>{
    badge(c,code,66,96,56,line)
    text(c,name,239,76,44,'#273d54',700,190)
    text(c,route.en,233,133,26,'#273d54',610,205)
  })
  if(spec.code.startsWith('K')){
    if(spec.code==='Ke')draw(c,A.airportMap,'#fafaf8',(w,h)=>{
      c.scale(w/640,h/320)
      systemMap(c,code,stops,run?.network)
    })
    else draw(c,A.strip,'#fafaf8',()=>stripMap(c,code,stops,run?.network))
    if(/^K[1cdfghi]/.test(spec.code))draw(c,A.metroStrip,'#fafaf8',(w,h)=>{
      c.scale(w/640,h/320)
      systemMap(c,code,stops,run?.network,true)
    })
    draw(c,A.map,'#fafaf8',()=>systemMap(c,code,stops,run?.network))
  }else tokyoNotices(c,name,stops,destination,line)
  const repaintCab=()=>{
    cabPrints(c,spec,destination,service,stops,run,code)
    texture.needsUpdate=true
  }
  repaintCab()
  if(spec.code.startsWith('K')){
    for(let i=0;i<(spec.code==='K1'||spec.code==='K2'?3:8);i++)draw(c,A['ad'+i],'#fff',(w,h)=>campaign(c,i,w,h))
    if(spec.code==='K5'){
      for(let i=0;i<8;i++)draw(c,A['woojin'+i],'#fff',(w,h)=>{
        text(c,lineFiveCar(spec.number,i),w/2,h*.53,203,'#171d25',650,231)
      })
      // Etched silver branches across both moving door leaves.
      draw(c,A.ad7,'#afb3b5',()=>{
        c.scale(2,1)
        for(let n=0;n<3;n++){
          const u=82+n*180,h=165+n*88
          c.strokeStyle='#d6dadc';c.lineWidth=3;c.beginPath()
          c.moveTo(u+6,512);c.bezierCurveTo(u-131,369,u+63,278,u-11,h-126);c.stroke()
          for(let j=0;j<6;j++){
            const x=u-16*Math.sin(j*.9),y=h-86+j*39,d=j%2?-1:1
            c.beginPath();c.moveTo(x,y)
            c.quadraticCurveTo(x+d*69,y-13,x+d*97,y-68)
            c.quadraticCurveTo(x+d*34,y-72,x,y)
            c.stroke()
          }
        }
      })
    }
    passengerSigns(c,spec.code==='Ke'?{...A,...airportLabels}:A,draw,spec.code)
    if(spec.code==='K2')draw(c,A.ad3,'#e3e4dc',(w,h)=>text(c,spec.number,w/2,h/2,304,'#17191d',650,w*.88))
  }else carriageAds(c,texture)
  // Like the static cab labels, these only change when switching cars.
  // Do not upload the full print atlas on an LCD frame or door animation.
  let printedCar=''
  const repaintCar=spec.code==='K9'?(id:string)=>{
    if(id===printedCar)return
    printedCar=id
    for(let n=1;n<=8;n++)draw(c,A['door9_'+n],'#f5f5f3',()=>lineNineDoor(c,id,n))
    texture.needsUpdate=true
  }:undefined
  repaintCar?.(spec.number)
  return {texture,repaintCab,repaintCar}
}

function tokyoNotices(c:Ctx,name:string,stops:readonly StopLabel[],destination:string,line:string){
  draw(c,A.doornote,'#fffaf0',()=>{
    block(c,3,2,250,54,'#e03922')
    text(c,'ご注意',127,30,37)
    block(c,21,75,100,146,'#f7bc1b',8);block(c,135,75,100,146,'#f7bc1b',8)
    for (const x of [49,162])block(c,x,90,47,76,'#ffffff',9)
    text(c,'◀   ▶',127,194,39,'#162238')
    text(c,'ドアにご注意',127,250,28,'#132945')
    text(c,'Mind the doors',127,288,23,'#132945')
  })
  draw(c,A.map,'#fffdf9',(w,h)=>{
    block(c,0,0,w,42,'#192b43')
    text(c,name+'   駅のご案内    /    LINE GUIDE',w/2,22,23)
    const columns=Math.ceil(stops.length/2)
    for(let j=0;j<2;j++){
      const list=stops.slice(j*columns,(j+1)*columns)
      const y=135+129*j
      stroke(c,line,8,[15,y],[w-15,y])
      for(let i=0;i<list.length;i++){
        const s=list[i]
        const x=25+(w-50)*i/Math.max(1,list.length-1)
        badge(c,s.code,x,y,14,line)
        const dy=Math.min(15,70/s.name.length)
        ;[...s.name].forEach((char,k)=>text(c,char,x,y-78+k*dy,dy,'#1d2a3c',600))
      }
    }
    block(c,0,h-26,w,26,'#e9e8ea')
    text(c,(stops[0]?.name||name)+'     ⇄     '+(stops.at(-1)?.name||destination),320,h-13,16,'#333948')
  })
  draw(c,A.access,'#096ab6',()=>{
    text(c,'♿',82,93,112)
    text(c,'優先席',256,70,51)
    text(c,'Priority Seat',252,130,27)
  })
  draw(c,A.call,'#fffdf4',()=>{
    block(c,0,0,224,92,'#c61e26')
    text(c,'非常通報器',112,46,36)
    text(c,'SOS',112,171,79,'#ce2026')
    text(c,'Emergency',112,237,28,'#1e2735')
    text(c,'Call Button',112,276,27,'#1e2735')
  })
  draw(c,A.caution,'#fde517',()=>{
    for(const [i,s] of [...(isKorean()?'⚠손 끼임 주의':'⚠引き込まれ注意')].entries())text(c,s,32,26+i*34,29,'#1b1e26')
  })
  draw(c,A.label,'#fcfbf3',()=>{
    c.scale(1,.6)
    block(c,0,0,480,55,'#283e5c')
    text(c,'車 内 の ご 案 内',240,29,32)
    text(c,'ご乗車ありがとうございます',240,91,27,'#253852')
    for(let j=0;j<6;j++)for(let i=0;i<27;i++)block(c,29+i*15,130+j*22,12,12,j===1?'#c8604e':'#809096')
    text(c,'Please keep the aisle clear.',240,287,23,'#313746')
  })
  // Passenger-facing labels follow the local language with an English subtitle.
  draw(c,A.staff,'#172232',()=>{
    text(c,'乗 務 員 室',256,82,67)
    text(c,'Crew only',256,180,49)
  })
  draw(c,A.doorLabel,'#fdfcf5',()=>{
    block(c,0,0,424,71,'#ba2d2d')
    text(c,'かけこみ乗車は',212,37,40)
    text(c,'おやめください',212,118,40,'#162534')
    text(c,'Please do not rush.',212,180,26,'#344357',500)
  })
}

function cabPrints(c:Ctx,spec:TrainSpec,destination:string,service:string,stops:readonly StopLabel[],run:RunLabels|undefined,code:string){
  const ko=spec.code.startsWith('K'),en=isEnglish()||isKorean(),line=linePalette[spec.code],route=displayLine(code)
  draw(c,A.cabStrip,'#262e31',()=>{
    const labels=isKorean()?['전조등','객실등','송풍','냉방','난방','방송','부저','기적']:en?['HEADLIGHTS','LIGHTS','FAN','COOL','HEAT','PA','BUZZER','HORN']:
      ['前照灯','室内灯','送 風','冷 房','暖 房','放 送','合 図','警 笛']
    labels.forEach((s,i)=>{
      block(c,5+128*i,21,117,86,'#12171d',4)
      if(en)legend(c,s,64+128*i,65,34,'#e4e1d2',107)
      else text(c,s,64+128*i,65,30,'#e4e1d2')
      text(c,tr('入','ON'),64+128*i,152,26,'#e4e1d2')
      text(c,tr('切','OFF'),64+128*i,222,26,'#e4e1d2')
    })
  })
  draw(c,A.status,'#151b20',()=>{
    const labels=isKorean()?['문닫힘','제동','정상','회생','비상','가속']:en?['DOORS','BRAKE','NORMAL','REGEN','EMERGENCY','POWER']:['戸 閉','常 用','定 位','回 生','非 常','力 行']
    labels.forEach((s,i)=>{
      const x=12+i%3*164,y=15+113*Math.floor(i/3)
      block(c,x,y,151,96,['#1b7c5c','#3e4445','#704419','#1d312d','#592420','#273331'][i],5)
      if(en)legend(c,s,x+76,y+49,38,i===0?'#e3fff1':'#aaa79c',137)
      else text(c,s,x+76,y+49,39,i===0?'#e3fff1':'#aaa79c')
    })
  })
  if(metroDesk(spec.code)||spec.code==='K1'){
    const lamps=spec.code==='K2'||spec.code==='K1'?cabLamps:['비상제동','출입문 닫힘','제동완해','확인','운전모드','경보']
    lamps.forEach((s,i)=>draw(c,A['switch'+i],'#191d21',(w,h)=>{
      c.fillStyle='#efeee6';c.font='600 '+(spec.code==='K2'||spec.code==='K1'?54:41)+'px "Seoul",sans-serif';c.fillText(s,w/2,h/2,w-8)
    }))
  }
  draw(c,A.runSheet,'#e8e4d6',(w,h)=>{
    block(c,0,0,w,11,line)
    const units=stops.findIndex(v=>v.name===destination)
    if(ko){
      const train=service===spec.number&&!run?.type?'자유 운전':'제 '+service+' 열차'
      text(c,route.name+'   정차역 일람표',w/2,46,30,'#192124',750,368)
      text(c,[train,run?.type,destination+'행'].filter(Boolean).join('    '),w/2,82,23,'#1a3947',650,368)
    }else if(en){
      legend(c,route.en+'  ·  Stops',w/2,46,33,'#192124',368)
      const dest=stops[units]?.en||place(destination)
      legend(c,displayText(service)+'   '+serviceType(run?.type||'各駅停車')+' to '+dest,w/2,82,24,'#1a3947',368)
    }else{
      text(c,route.name+'    停車駅一覧',w/2,46,31,'#192124',750)
      text(c,displayText(service)+'    '+displayText(run?.type||'')+'   '+destination+' 行',w/2,82,23,'#1a3947',750,370)
    }
    const arr=run?.calls?.length?run.calls:units===0?stops.toReversed():Array.from(stops)
    const cols=arr.length>15?2:1,n=Math.ceil(arr.length/cols)
    const step=Math.min(36,364/Math.max(n,1))
    if(ko||en){
      for(let k=0;k<cols;k++){
        const x=13+k*188
        legend(c,ko?'역번호':'CODE',x+27,110,17,'#313e40',46)
        legend(c,ko?'역  명':'STATION',x+(cols===1?175:118),110,17,'#313e40',90)
      }
      if(cols===1)legend(c,'km',346,110,17,'#313e40',44)
    }else text(c,cols===1?'駅番号         駅　名         営業キロ':'駅番号       駅 名             駅番号       駅 名',w/2,113,16,'#313e40',650)
    arr.forEach((s,i)=>{
      const a=i%n,k=Math.floor(i/n),x=13+k*188,y=128+a*step
      const span=cols===1?374:185
      block(c,x,y,span,step,a%2===0?'#d1d8cc':'#edebdf')
      stroke(c,'#8d999b',1,[x,y],[x+span,y])
      const size=clampSize(step*.73)
      if(ko||en){
        const font=Math.min(24,step*.82)
        legend(c,displayCode(s.code),x+27,y+step/2,font,'#38495a',44)
        legend(c,ko?s.name:s.en||place(s.name),x+(cols===1?175:118),y+step/2,font,'#141b24',cols===1?235:126)
        if(cols===1&&typeof s.d==='number')legend(c,(s.d/1000).toFixed(1),x+333,y+step/2,font,'#243a4a',58)
      }else{
        text(c,displayCode(s.code),x+(cols===1?40:33),y+step/2,size,'#38495a',500,53)
        text(c,s.name,x+(cols===1?176:122),y+step/2,size,'#141b24',600,cols===1?161:112)
        if(cols===1&&typeof s.d==='number')text(c,(s.d/1000).toFixed(1),x+305,y+step/2,size,'#243a4a',550)
      }
      if(s.name===destination)stroke(c,'#be3323',3,[x+8,y+step-3],[x+span-6,y+step-5])
    })
    stroke(c,'#3a4846',2,[11,121],[11,h-13],[w-11,h-13],[w-11,121],[11,121])
    function clampSize(n:number){return Math.min(22,Math.max(13,n))}
  })
  draw(c,A.turnLabel,'#ddd8c3',()=>text(c,tr('前進　　切　　後進','FWD     OFF     REV'),260,48,49,'#172021',700,498))
  draw(c,A.buttonLabel,'#252c31',()=>text(c,tr('停 車　 確 認　 出 発','STOP    ACK    START'),260,50,47,'#d7d8cc',700,498))
  draw(c,A.lockLabel,'#efc426',()=>text(c,tr('発車時　戸閉確認','CHECK DOORS'),260,55,54,'#261e16',700,498))
  draw(c,A.register,'#ebe9dc',()=>{
    text(c,tr('車　両　番　号','CAR NUMBER'),260,49,37,'#282b2a')
    text(c,spec.number,260,139,101,'#181e29',550)
  })
  draw(c,A.notch,'#11181e',()=>{
    for(let i=-8;i<=5;i++){
      const y=17+(i+8)*36
      block(c,4,y,34,4,i===0?'#ffd124':'#aaadac')
      text(c,i===0?'N':(i>0?'P':'B')+Math.abs(i),96,y+4,30,i===0?'#ffd124':'#e3e2d5')
    }
  })
  draw(c,A.safety,'#f5c837',()=>text(c,tr('計器・進路　確認','CHECK GAUGES & ROUTE'),280,83,en?42:65,'#211e1c',700,536))
  draw(c,A.key,'#171c24',()=>{
    text(c,tr('停　止　　　運　転','STOP        RUN'),280,44,44,'#eeeae1')
    text(c,tr('起 動　　中 立　　入','START     NEUTRAL     ON'),280,118,36,'#eeeae1',700,538)
  })
  draw(c,A.driver,'#eaebe2',()=>{
    if(spec.code==='K2'){
      c.translate(280,96);c.rotate(Math.PI/2)
      text(c,'출입문 확인',0,-42,64,'#c53124',750,495)
      text(c,'진로 및 계기 확인',0,39,54,'#202329',600,517)
      return
    }
    text(c,tr('指差確認','POINT & CALL'),280,56,59,'#af2925',750,530)
    text(c,tr('戸閉よし　進路よし','Check doors and route'),280,141,41,'#1d2632',700,532)
  })
  draw(c,A.breakers,'#cccbbd',()=>{
    const labels=ko?['객실등','전조등','표지등','차내방송','행선표시','안내표시']:en?['Lights','Headlights','Markers','PA','Destination','Info']:['室内灯','前照灯','標識灯','車内放送','行先表示','案内表示']
    block(c,10,14,404,99,'#262925')
    for(let i=0;i<labels.length;i++){
      const x=47+i*66
      block(c,x-28,120,56,152,'#eeecdf')
      if(en&&!ko){
        c.save();c.translate(x,196);c.rotate(-Math.PI/2)
        legend(c,labels[i],0,0,30,'#323637',138)
        c.restore()
      }else [...labels[i]].forEach((letter,k)=>text(c,letter,x,151+31*k,26,'#323637',600))
    }
  })
}
// Compact consist and equipment pages, using only live simulation inputs.
function tgis(c:Ctx,f:TrainSpec,next:string,number:string,speed:number,notch:number,left:number,right:number,atStation:boolean,limit:number,brakes?:BrakeBlend,now?:number){
  const bg='#21263a',frame='#718094',cyan='#98e5ff',active='#7ceaac',warn='#ffb349'
  block(c,0,0,512,340,bg)
  const cell=(x:number,y:number,w:number,h:number,label:string,color=cyan,fill=bg,size=16)=>{
    block(c,x,y,w,h,frame)
    block(c,x+1,y+1,w-2,h-2,fill)
    text(c,label,x+w/2,y+h*.52,size,color,500,w-5)
  }
  // The header carries the time of day, as on the monitors of Lines 2-8.
  cell(3,3,85,33,'종합 정보','#fff','#415775',17)
  cell(88,3,98,33,'차량 '+f.number)
  cell(186,3,98,33,number===f.number?'자유 운전':'열번 '+number)
  cell(284,3,82,33,now===undefined?'':cabTime(now),'#fbef98',bg,16)
  cell(366,3,143,33,(atStation?'정차 ':'다음 ')+next,'#ffdc8a',bg,18)
  const dx=438/f.count
  cell(3,44,64,26,'호차')
  const lamps=(y:number,x:number,opened:boolean)=>{
    for(let k=0;k<f.doors.length;k++){
      const w=(dx-6)/f.doors.length
      block(c,x+3+k*w,y,w-2,9,opened?warn:active)
    }
  }
  for(let i=0;i<f.count;i++){
    const x=68+i*dx
    cell(x,44,dx-1,26,String(i+1),i===0?'#232434':'#fff',i===0?cyan:bg)
    lamps(76,x,left>.01)
    block(c,x+1,88,dx-3,24,'#cbd2dc',i===0||i===f.count-1?6:1)
    for(let j=0;j<4;j++)block(c,x+5+j*(dx-8)/4,92,(dx-12)/4,8,'#263445')
    for(const k of [.22,.78])circle(c,x+dx*k,112,4,frame)
    lamps(121,x,right>.01)
  }
  text(c,'출입문',34,102,17,'#d7dbdb',500)
  if(brakes){
    const doors=left>.01?right>.01?'양쪽 열림':'왼쪽 열림':right>.01?'오른쪽 열림':'닫힘'
    brakeMatrix(c,brakes,false,notch,doors)
  }else{
    for(const [j,label] of ['좌측문','우측문','제동'].entries()){
      const y=137+j*28
      cell(3,y,64,27,label)
      const on=j===2?notch<0:j===0?left>.01:right>.01
      for(let i=0;i<f.count;i++)cell(68+i*dx,y,dx-1,27,j===2?on?'체결':'완해':on?'열림':'닫힘',on?warn:active,bg,15)
    }
    const handle=notch===-9?'EB':notch<0?'B'+(-notch):notch>0?'P'+notch:'N'
    for(const [j,[label,value]] of [['속도',Math.round(speed)+' km/h'],['제한',limit+' km/h'],['주간제어기',handle],['출입문',left||right?'열림':'전체 닫힘']].entries()){
      cell(3+j*127,226,125,24,label,cyan)
      cell(3+j*127,250,125,36,value,'#fbef98',bg,21)
    }
  }
  for(const [i,title] of ['종합','차량','출입문','고장','공조','운전','설정'].entries())cell(3+i*72.5,296,71,40,title,'#f8f9fa',i?'#374760':'#16669c',17)
}

function speedDial(c:Ctx,speed:number,notch:number,old:boolean,limit:number) {
  const cx=220,cy=180,r=126
  const angle=(n:number)=>Math.PI*(.78+n/120*1.44)
  const pos=(i:number,k:number):[number,number]=>[cx+k*Math.cos(angle(i)),cy+k*Math.sin(angle(i))]
  if(old){
    circle(c,cx,cy,154,'#080b0e')
    circle(c,cx,cy,145,'#d7d4c3')
    circle(c,cx,cy,139,'#edead9')
  } else {
    circle(c,cx,cy,148,'#172439')
    circle(c,cx,cy,142,'#101c2a')
  }
  const fg=old?'#1d2528':'#dae9f7'
  const over=limit>0&&speed>limit+.4
  if(limit>0){
    c.beginPath();c.arc(cx,cy,r+13,angle(limit),angle(120))
    c.strokeStyle=over?'#ff563e':'#a44a39';c.lineWidth=6;c.stroke()
    stroke(c,over?'#ff4221':'#ffd13a',5,pos(limit,r+20),pos(limit,r-9))
    block(c,8,98,68,96,over?'#bf2814':'#202931',5)
    text(c,tr('制限','LIMIT'),42,124,20,'#ffe594',700,60)
    text(c,String(limit),42,164,36,'#fff29a',700,62)
  }
  for(let i=0;i<=120;i+=2){
    const major=i%10===0
    stroke(c,fg,major?3:1.2,pos(i,r-(major?15:7)),pos(i,r+1))
    if(major)text(c,''+i,...pos(i,r-32),19,fg,500)
  }
  if(!old){
    c.beginPath();c.arc(cx,cy,r+7,angle(0),angle(Math.min(120,speed)))
    c.strokeStyle='#5ad9c1';c.lineWidth=7;c.stroke()
  }
  text(c,'km/h',cx,cy-41,15,fg,500)
  stroke(c,old?'#9d2314':'#ffc55b',5,[cx,cy],pos(speed,r-14))
  circle(c,cx,cy,13,old?'#263035':'#ffcd77')
  block(c,168,219,103,55,'#050a0f',5)
  text(c,String(Math.round(speed)),cx,250,48,over?'#ff6242':'#fff6d8',500)
  const power=notch>0,brake=notch<0
  const name=power?'P'+notch:brake?notch<=-9?'EB':'B'+(-notch):'N'
  text(c,tr('運転','NOTCH'),441,47,22,'#becbdc',700,112)
  block(c,390,71,102,62,power?'#14684e':brake?'#835124':'#3a4654',4)
  text(c,name,441,105,36)
  for(let i=-8;i<=5;i++) {
    const active=i>0?i<=notch:i<0?i>=notch:true
    block(c,405,207-i*11,72,8,!active?'#324055':i>0?'#73f6c6':i<0?'#ffaf54':'#f0f0eb',1)
  }
  text(c,brake?tr('ブレーキ','BRAKE'):power?tr('力 行','POWER'):tr('惰 行','COAST'),442,310,isEnglish()?20:17,'#c8deeb',700,108)
}
export function printing(spec:TrainSpec,destination:string,service:string,stops:readonly StopLabel[],run?:RunLabels,code=spec.code) {
  if(spec.code==='Ke')spec={...spec,number:airportLead(stops,run?.calls,destination)}
  if(spec.code==='K2'&&lineTwoReverse(code,run?.calls??[],destination)){
    if(service===spec.number)service=''
    spec={...spec,number:rearNumber(spec)}
  }
  const {texture:atlas,repaintCab,repaintCar}=decals(spec,destination,service,stops,run,code)
  const {ctx:c,texture:display}=sheet(1152,628,run?.lowDetail?.125:1)
  display.minFilter=LinearFilter
  display.generateMipmaps=false
  let oldKey='',oldPage='',callIndex=0
  const calls=run?.calls??stops
  const lcd=spec.code.startsWith('K')&&!['311047','5111'].includes(spec.number)
  const endLed=gangwayLed(code,spec.number)
  const sideLcd=spec.code==='K5'||spec.code==='K6'
  const airportCab=spec.code==='Ke'&&!run?.lowDetail
  const arrivalPages=spec.code.startsWith('K'),repeaters=spec.code==='K1'||spec.code==='K2'
  let sequence='',since=0,car=0
  const setCar=(index:number)=>{
    car=index
    oldKey=''
    if(arrivalPages)oldPage=''
    // KORAIL's six-digit EMU number has a single position digit between
    // the series and set. Only interpolate a complete ten-car formation.
    // https://k-raildex.com/trains/?group=all
    let number=metroCar(spec,index)
    if(spec.code==='K1'){
      if(spec.count===10&&/^31[12]0\d{2}$/.test(spec.number))
        number=spec.number.slice(0,3)+index+spec.number.slice(4)
      else if(index===0)number=spec.number
      else if(index===spec.count-1)number=rearNumber(spec)
    }
    // Four-digit VVVF sets 217, 245, 258, 316 and 458 have consecutive
    // position digits. On a reversed Line 2 run the first cab is 29xx,
    // 25xx or 23xx and the labels must count down from that end.
    // https://m.namu.moe/w/서울교통공사/차량번호
    if(/^K[2349]$/.test(spec.code)){
      const position=spec.number[1]==='0'?index:spec.count-1-index
      number=spec.number[0]+position+spec.number.slice(2)
      repaintCar?.(number)
    }
    draw(c,D.car,'#112139',(_,h)=>{
      c.scale(1,h/128)
      text(c,String(index+1),64,69,91,'#f6f6ec',700,109)
    })
    if(spec.code==='Ke'){
      // 2823 ② above the inter-car doorway. The front and rear cab
      // meshes have opposite local orientations.
      const reversed=(spec.number===airportCars[5])!==(index===spec.count-1)
      for(const [i,area] of [D.carLabel,D.hotline].entries())draw(c,area,'#97cc9e',(_,h)=>{
        c.scale(1,h/34)
        c.strokeStyle='#19371f';c.lineWidth=1.1;c.strokeRect(3,2.5,122,29)
        text(c,airportCar(spec.number,index),47,18,28,'#141b1e',690,83)
        c.beginPath();c.arc(108,17,12,0,2*Math.PI);c.stroke()
        text(c,String(reversed?2-i:i+1),108,18,19,'#141b1e',650,19)
      })
      display.needsUpdate=true
      return
    }
    if(spec.code.startsWith('K'))draw(c,D.hotline,'#f5f5f1',()=>{
      const id=number??(index===0?spec.number:index===spec.count-1?rearNumber(spec):'')
      block(c,3,2,86,10,'#164c3b')
      text(c,'전동차 내 화재발생 시',45,7,7)
      text(c,'알림     통보     대피',45,19,8,'#253031')
      block(c,3,25,86,6,'#19657a')
      circle(c,108,17,14,'#152b31');circle(c,108,17,12.7,'#fff')
      text(c,id?id+'호':String(index+1)+'호차',108,17,10,'#121c1b',800,24)
    })
    draw(c,D.carLabel,sideLcd?'#e1e1db':'#c9cbc6',()=>{
      if(number&&spec.code==='K1'){
        c.fillStyle='#1a2129'
        c.font='750 39px "Korail","Barlow Condensed",sans-serif'
        c.fillText(number,64,34,118)
      }else if(number)text(c,number,64,34,48,'#1a2129',750,121)
      else text(c,(index+1)+(spec.code.startsWith('K')?'호차':'号車'),64,34,34,'#1a2129',700,105)
    })
    display.needsUpdate=true
  }
  const update=(speed:number,notch:number,left:number,right:number,next:string,atStation=left>.01||right>.01,limit=0,time=0,doorSide=0,remaining=Infinity,dispatch?:CabDisplay,changeover?:ChangeoverState,brakes?:BrakeBlend)=>{
    const visit=arrivalPages?dispatch?.callIndex:undefined
    const phase=[next,atStation,remaining<350,visit].join('|')
    if(phase!==sequence||time<since){sequence=phase;since=time}
    const page=arrivalPages?passengerPage(spec.code,time-since,atStation||remaining<350):0
    const now=dispatch?.now??run?.clock?.()
    const minute=/^K[6789bgilmnop]$/.test(spec.code)&&now!==undefined?Math.floor(now/60):''
    const speedKmh=Math.round(speed)
    const ad=arrivalPages?Math.floor(time/12)%4:undefined
    const englishLed=endLed&&Math.floor((time-since)/3)%2===1
    const displayKey=[phase,doorSide,page,englishLed,left>.01,right>.01,minute,ad,/^K[lop]$/.test(spec.code)?speedKmh:''].join('|')
    const side=left>.01?'左側':right>.01?'右側':''
    const second=spec.code.startsWith('K')&&!metroDesk(spec.code)&&now!==undefined?Math.floor(now):''
    const key=[speedKmh,repeaters&&speed>limit+.4,notch,left>.01,right>.01,displayKey,limit,dispatch?.now,dispatch?.ato,second,
      changeover&&changeoverKey(changeover),brakes&&brakeKey(brakes)].join('|')
    if(oldKey===key)return
    oldKey=key
    const station=stops.find(s=>s.name===next)
    const en=isEnglish()||isKorean()
    if(!airportCab)draw(c,D.speed,'#0c1522',()=>{
      if(spec.code==='K6')arcSpeed(c,speed,limit,notch,dispatch)
      else if(metroDesk(spec.code))metroSpeed(c,speed,limit,notch,!!side,dispatch)
      else speedDial(c,speed,notch,spec.code==='N'||spec.code==='S',limit)
      if(changeover)changeoverAlert(c,changeover,spec.code==='K4')
    })
    if(!airportCab&&spec.code.startsWith('K')){
      const dialCount=metroDesk(spec.code)||spec.code==='K1'?3:2
      for(let i=0;i<dialCount;i++)draw(c,D['dial'+i],'#191b1c',()=>pressureGauge(c,i,brakes))
      if(repeaters){
        draw(c,D.speedReadout,'#150c10',()=>digitalRepeater(c,speed))
        cabIndicators(speed,limit,notch,!!side,atStation).forEach((on,i)=>
          draw(c,D['indicator'+i],'#141517',()=>annunciator(c,i,on)))
      }else draw(c,D.speedReadout,'#100f16',(w,h)=>text(c,String(Math.round(speed)).padStart(3,'0'),w/2,h/2,49,'#ff3860'))
    }
    if(!airportCab)draw(c,D.consist,'#101b25',()=>{
      if(spec.code.startsWith('K')){
        if(metroDesk(spec.code))metroTgis(c,spec,next,service,speed,notch,left,right,atStation,dispatch,brakes)
        else tgis(c,spec,next,service,speed,notch,left,right,atStation,limit,brakes,now)
        if(spec.code==='K1'||spec.code==='K4')changeoverStrip(c,changeover)
        return
      }
      block(c,0,0,512,44,'#38526f')
      text(c,tr('車両情報','Train status'),en?96:75,23,en?26:22)
      text(c,spec.number,435,23,21,'#f4f0b4',500)
      const doorInk=side?'#ffb545':'#58e0a9'
      if(isKorean()){
        text(c,atStation?'정차역':'다음 역',55,80,21,'#b7c3d4')
        text(c,next,202,80,34,'#fff',600,190)
        text(c,left>.01?'좌측 열림':right>.01?'우측 열림':'닫힘',420,80,24,doorInk)
      }else if(en){
        const state=left>.01&&right>.01?'Both open':left>.01?'Left open':right>.01?'Right open':'Closed'
        legend(c,atStation?'AT':'NEXT',48,69,22,'#bfd2e4',69)
        legend(c,station?displayCode(station.code):displayCode(code),48,99,24,'#91c9e8',70)
        legend(c,station?.en||place(next),212,83,37,'#fff',246)
        block(c,343,52,2,64,'#36485c')
        legend(c,'DOORS',426,67,20,'#bfd2e4',145)
        legend(c,state,426,98,30,doorInk,147)
      }else{
        text(c,atStation?'停車駅':'次駅',55,80,20,'#b7c3d4')
        text(c,next,203,79,31,'#fff',600,190)
        text(c,side?side+'開扉':'全閉',425,81,24,doorInk)
      }
      const dx=456/spec.count
      for(let i=0;i<spec.count;i++){
        block(c,26+i*dx,151,dx-4,51,i===car?'#69c5ea':'#b9c8cf',3)
        text(c,String(i+1),26+(i+.5)*dx,179,23,'#192434')
        for(let j=0;j<spec.doors.length;j++){
          const x=29+i*dx+j*(dx-8)/spec.doors.length
          block(c,x,129,6,14,left>.01?'#ffba46':'#49c499')
          block(c,x,211,6,14,right>.01?'#ffba46':'#49c499')
        }
        block(c,26+i*dx,247,dx-5,29,'#325c82',3)
        if(isKorean())text(c,side?'열림':'닫힘',24+(i+.5)*dx,262,16,'#fff',600,dx-9)
        else if(en)legend(c,side?'Open':'Closed',24+(i+.5)*dx,262,19,'#fff',dx-9)
        else text(c,side?'開':'閉',25+(i+.5)*dx,264,16)
      }
      const tabs=isKorean()?['상태','기기','정보','냉방','안내','설정']:en?['Status','Equip.','Info','A/C','Guide','Setup']:['状態','機器','情報','空調','案内','設定']
      tabs.forEach((label,i)=>{
        block(c,3+i*85,297,80,38,i===0?'#3375b6':'#36465b')
        text(c,label,43+i*85,317,18,'#fff',700,74)
      })
    })
    if(airportCab)airportDisplay(c,spec,speed,limit,notch,left,right,next,atStation,brakes)
    if(oldPage!==displayKey)draw(c,D.travel,'#f9faf5',(w,height)=>{
      oldPage=displayKey
      if(lcd){
        c.scale(w/1280,height/360)
        // Circular and returning services can visit a named station twice.
        if(visit!==undefined&&calls[visit]?.name===next)callIndex=visit
        if(calls[callIndex]?.name!==next){
          const forward=calls.findIndex((s,i)=>i>=callIndex&&s.name===next)
          callIndex=forward<0?calls.findIndex(s=>s.name===next):forward
        }
        const door=doorSide||(left>.01?-1:right>.01?1:0)
        const passengerCar=spec.code==='Ke'?airportCar(spec.number,car):String(car+1)
        passenger(c,code,calls,run?.network,next||destination,destination,
          door,atStation,remaining<350,page,callIndex,now,ad,passengerCar,
          (left>.01?-1:right>.01?1:0)*(car===spec.count-1?-1:1),spec.number,run?.type,speedKmh,remaining)
        if(endLed){
          // The narrow gangway LED shares the bottom of the ad texture.
          c.translate(640,280)
          gangwayBoard(c,code,next,calls[callIndex]?.en??station?.en??next,door,atStation||remaining<350,englishLed)
          matrix(c,640,80)
        }
        return
      }
      const h=172
      c.scale(1,height/h)
      if(spec.code==='K1'){
        korailLed(c,w,h,next,station?.en??next,atStation||remaining<350,
          doorSide||(left>.01?-1:right>.01?1:0),page,destination)
        matrix(c,w,h);return
      }
      const color=linePalette[spec.code]
      block(c,0,0,172,h,color)
      text(c,atStation?'ただいま':'つぎは',86,63,33)
      text(c,atStation?'Now':'Next',86,111,27)
      badge(c,station?.code||code,255,85,65,color)
      text(c,next||destination,539,62,68,'#09192a',750,390)
      text(c,station?.en||displayLine(code).en,537,127,34,'#263557',500,380)
      block(c,772,16,2,136,'#c0c8d6')
      text(c,destination+' 行き',899,55,32,'#19243a',700,220)
      text(c,side?side+'のドア':displayText(run?.type||'各駅停車'),899,114,25,'#29364d',700,215)
      block(c,172,h-7,w-172,7,color)
    })
    display.needsUpdate=true
  }
  const refreshLanguage=()=>{
    repaintCab()
    // Force the next frame to refresh both monitors even when stationary.
    oldKey=oldPage=''
  }
  if(!run?.lowDetail)update(0,0,0,0,stops[0]?.name||destination)
  return {atlas,display,update,setCar,refreshLanguage}
}
