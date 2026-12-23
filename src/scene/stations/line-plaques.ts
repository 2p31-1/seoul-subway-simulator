import type {Line,Stop} from '../../lines.ts'
import type {Platform} from '../../course.ts'
import {arrow,ink,pill,text,white,type Ctx,type Panel} from '../station-plaques.ts'
import {readings} from '../signReadings.ts'

// Wall name boards of the lines 3 and 4 underground platforms. Seoul Metro
// lays a coloured strip along the whole wall and sets a white capsule over
// it. KORAIL hangs the capsule alone, with its strip under the ceiling.
// Sizes follow the 0.2 m tiles in the photographs of 325, 428 and 440.
const metro:Record<string,[from:number,to:number,not:string[]]>={
  // 339 has a high strip and 421 a renewed wall. The rest are in `boards`.
  K3:[320,349,['328','329','331','335','339']],K4:[414,434,['421','431']]
}
const rail:Record<string,string[]>={
  K3:['310','312','313','315'],K4:['436','437','438','439','440','441','442']
}
// The renewed walls of the Ilsan line have no strip at all. Two orange wings
// with rounded ends name the neighbours beside the capsule.
const winged=['311','317','318']
// Framed boards of the renewed walls and of the 2010 and 2022 extensions.
// [frame, ground, lettering, width, height]
// station-plaques.ts imports this file, so its colours are not ready yet here.
const black='#1c2025'
type Board=[frame:string,ground:string,letters:string,width:number,height:number]
const night:Board=['#1d1f22','#3f4247','#f4f5f6',1.66,1]
const boards:Record<string,Board>={
  'K3/328':['#ecebe6','#f7f7f8',black,1.66,.8],'K3/329':['#dc6a33','#f5f5f8',black,1.44,1.02],
  'K3/331':['#dc6a33','#efeef6',black,1.66,.92],'K3/350':['#dc6a33','#f7f6f5',black,1.52,.9],
  'K4/405':night,'K4/406':['#26282b','#7d828e','#f7f8fa',2.1,.84],'K4/408':['#26282b','#6b7080','#f7f8fa',1.66,1],
  'K4/413':['#3c93c4','#f6f5f3',black,1.5,.96]
}
const tones:Record<string,[string,number]>={K3:['#ea7a35',0xea7a35],K4:['#2f94cf',0x2f94cf]}

/** Walls where the strip ends with the neighbouring names instead of running on. */
const short=['K4/423','K4/436']

/** Raised platforms whose capsule and strip stand on posts before the windows.
 * The strip goes on past the board for this far on either side. At Dongjak
 * the board hangs from the window frame and the strip ends with it. */
const raised=['409','410','412','431']
export const stripReach=(code:string)=>code==='431'?0:3.4
export const windowStrip=(line:string,code:string)=>line==='K4'&&raised.includes(code)?tones.K4[1]:undefined

export function linePlaque(line:Line,st:Platform):Panel|undefined{
  const windows=st.outside&&windowStrip(line.code,st.stop.code)!==undefined
  if(st.outside&&!windows)return hung(line,st)
  const {code}=st.stop,range=metro[line.code],tone=tones[line.code]
  if(!range)return
  const [css,hex]=tone,strip=windows||+code>=range[0]&&+code<=range[1]&&!range[2].includes(code)
  if(line.code==='K4'&&code==='435')return portrait(st)
  const wings=line.code==='K3'&&winged.includes(code)
  const board=boards[line.code+'/'+code]
  if(line.code==='K3'&&code==='339')return printed(st,css,hex)
  if(board)return framed(st,css,board)
  // The two newest Line 3 walls carry only letters, under a row of light boxes.
  if(line.code==='K3'&&(code==='351'||code==='352'))return lettered(st)
  if(!strip&&!wings&&!rail[line.code].includes(code))return
  const wide=strip||wings,w=wide?2048:1024
  return {width:wide?4.16:2.08,height:.52,px:w,py:256,enamel:true,
    bands:wings||short.includes(line.code+'/'+code)?[]:[strip?[2.49,.24,hex]:line.code==='K4'?[4.2,.3,0x3d74b4]:[3.63,.26,hex]],
    paint(p:Ctx,side:number,prev?:Stop,next?:Stop){
      if(strip){
        p.fillStyle=css;p.fillRect(0,69,w,118)
        for(const [stop,o] of [[prev,-side],[next,side]] as const){
          if(!stop)continue
          const x=1024+o*782,tint=stop===next?white:'#f6dcc9'
          pill(p,x-190,98,60,60,30,white)
          text(p,stop.code,x-160,129,28,52,css)
          text(p,stop.name,x-44,129,48,158,tint)
          text(p,stop.en,x+116,110,25,146,tint)
          text(p,readings[stop.name]??'',x+116,146,19,146,tint,500)
        }
        if(next)arrow(p,1024+side*545,128,side,46,white)
      }
      if(wings){
        for(const [stop,o] of [[prev,-side],[next,side]] as const){
          if(!stop)continue
          const ahead=stop===next,tint=ahead?ink:'#8d4a2b'
          p.save()
          // The wing stops short of the capsule along its own outline.
          p.beginPath();p.roundRect(o<0?72:1376,28,600,200,[o<0?100:0,o<0?0:100,o<0?0:100,o<0?100:0]);p.clip()
          p.fillStyle='#e8703a';p.fillRect(0,0,2048,256)
          pill(p,500,-10,1048,276,138,'#5a4a42');pill(p,508,-6,1032,268,134,'#dcdcda')
          p.restore()
          const x=1024+o*700
          pill(p,x-124,68,60,60,30,ahead?white:'#6d6763')
          text(p,stop.code,x-94,99,27,50,ahead?css:white)
          text(p,stop.name,x+24,98,58,160,tint)
          text(p,stop.en,x,150,26,240,tint)
          text(p,readings[stop.name]??'',x,186,22,240,tint,500)
          if(ahead)arrow(p,1024+o*880,128,o,64,ink)
        }
      }
      p.save();p.translate((w-1024)/2,0)
      pill(p,2,2,1020,252,126,css)
      pill(p,25,25,974,206,103,'#f1f1ef')
      pill(p,52,60,136,136,68,css)
      text(p,code,120,130,60,116,line.code==='K3'?ink:white)
      text(p,st.stop.name.length>4?st.stop.name:st.stop.name.split('').join('  '),568,86,86,640)
      text(p,st.stop.en,568,152,37,640)
      text(p,readings[st.stop.name]??'',568,202,31,600,ink,500)
      p.restore()
    }}
}

// Seonbawi: an upright frame on the renewed white panels, with the station
// above the rule and the direction of travel below it.
function portrait(st:Platform):Panel{
  const blue='#1f63ad',light='#4aa3dc'
  return {width:.9,height:1.31,px:528,py:768,edge:0xd9dbdc,enamel:true,bands:[],
    paint(p:Ctx,side:number,prev?:Stop,next?:Stop){
      p.fillStyle=white;p.fillRect(0,0,528,768)
      p.fillStyle=blue;p.fillRect(10,10,508,748)
      p.fillStyle='#f4f5f5';p.fillRect(28,28,472,442);p.fillRect(28,488,472,252)
      pill(p,209,58,110,110,55,light);text(p,st.stop.code,264,115,48,92,white)
      text(p,st.stop.name.split('').join(' '),264,252,104,400)
      text(p,st.stop.en,264,344,44,400)
      text(p,readings[st.stop.name]??'',264,406,36,400,ink,500)
      for(const [stop,o] of [[prev,-side],[next,side]] as const){
        if(!stop)continue
        const x=264+o*142,ahead=stop===next
        pill(p,x-27,518,54,54,27,ahead?blue:light);text(p,stop.code,x,546,24,46,white)
        text(p,stop.name,x,614,44,170,ahead?ink:'#55585b')
        text(p,stop.en,x,656,20,170,ahead?ink:'#55585b')
        text(p,readings[stop.name]?.split(' ')[0]??'',x,686,18,170,ink,500)
      }
      if(next)arrow(p,264,600,side,76,ink)
    }}
}

const plain=(name:string)=>name.length>3?name:name.split('').join(' ')

function framed(st:Platform,tone:string,[frame,ground,letters,width,height]:Board):Panel{
  const px=1024,py=Math.round(px*height/width)
  return {width,height,px,py,edge:parseInt(frame.slice(1),16),enamel:true,bands:[],
    paint(p:Ctx,side:number,prev?:Stop,next?:Stop){
      const u=py/614,name=plain(st.stop.name),faint=letters===black?'#7b7d82':'#c3c7cd'
      p.fillStyle=frame;p.fillRect(0,0,px,py)
      p.fillStyle=ground;p.fillRect(18,18,px-36,py-36)
      const wide=Math.min(560,name.length*88*u),x=560
      pill(p,x-wide/2-106*u,62*u,84*u,84*u,42*u,tone);text(p,st.stop.code,x-wide/2-64*u,106*u,36*u,72*u,white)
      text(p,name,x,106*u,98*u,wide+20,letters)
      text(p,st.stop.en,x,190*u,46*u,640,letters)
      text(p,readings[st.stop.name]??'',x,244*u,34*u,640,letters,500)
      const y=334*u,line=letters===black?'#77797d':letters
      p.fillStyle=line
      for(let i=0;i<46;i++)p.fillRect(112+i*17.4,y-3,10,6)
      pill(p,512-14,y-14,28,28,14,line);pill(p,512-8,y-8,16,16,8,ground)
      if(next)arrow(p,512+side*428,y,side,58*u,line)
      for(const [stop,o] of [[prev,-side],[next,side]] as const){
        if(!stop)continue
        const at=512+o*238,hue=stop===next?letters:faint
        pill(p,at-12,y-12,24,24,12,line)
        text(p,plain(stop.name),at,418*u,58*u,350,hue)
        text(p,stop.en,at,476*u,30*u,350,hue)
        text(p,readings[stop.name]??'',at,518*u,24*u,350,hue,500)
      }
    }}
}

// Express Bus Terminal: the names are printed straight on a high strip.
function printed(st:Platform,css:string,hex:number):Panel{
  return {width:4.16,height:.36,px:2048,py:178,at:2.6,enamel:true,bands:[[2.6,.36,hex]],
    paint(p:Ctx,side:number,prev?:Stop,next?:Stop){
      p.fillStyle=css;p.fillRect(0,0,2048,178)
      pill(p,612,46,86,86,43,white);text(p,st.stop.code,655,91,36,70,css)
      text(p,st.stop.name,960,91,88,480,white)
      text(p,st.stop.en,1360,64,40,300,white);text(p,readings[st.stop.name]??'',1360,118,28,300,white,500)
      for(const [stop,o] of [[prev,-side],[next,side]] as const){
        if(!stop)continue
        const x=1024+o*800,tint=stop===next?white:'#f6dcc9'
        text(p,stop.name,x,70,56,230,tint);text(p,stop.en,x,128,26,230,tint)
      }
      if(next)arrow(p,1024+side*600,91,side,60,white)
    }}
}

function lettered(st:Platform):Panel{
  const hue='#34383c'
  return {width:2.2,height:1.1,px:1024,py:512,enamel:true,bands:[[3.6,.34,0xfdfdfb]],
    paint(p:Ctx,side:number,prev?:Stop,next?:Stop){
      const name=st.stop.name,half=name.length*56
      text(p,name,512,96,112,640,hue);text(p,st.stop.code,512+half+58,66,42,90,hue)
      text(p,st.stop.en,512,192,44,640,hue)
      text(p,readings[name]?.split(' ')[0]??'',512,246,36,640,hue,500)
      if(next){
        p.save();p.translate(512+side*(half+(side>0?150:70)),104);p.scale(side,1);p.fillStyle=hue
        p.fill(new Path2D('M-16 -20L18 0L-16 20Z'));p.restore()
      }
      for(const [stop,o] of [[prev,-side],[next,side]] as const)
        if(stop)text(p,stop.name,512+o*330,372,64,300,stop===next?hue:'#8b9094')
    }}
}

// The blue board KORAIL hangs under the canopies from Geumjeong to Oido. The
// neighbour behind the train is dimmed. The yellow bar folds up into a barb
// at the end the train leaves by. Proportions follow the photographs of 443,
// 446, 451, 453 and 455. The other stations share them.
// Boards of the Gyeongui-Jungang and Gyeongchun lines whose numbers sit in
// green discs. Boards seen elsewhere on these lines have open white rings.
// 110, 119, 120, 123, 325, 335 and 336 have no legible photograph and follow
// the green disc.
const discs:Record<string,string[]>={
  Kc:['K110','K120','K121','K122','K123','K135','K136','K137','K315','K318','K319','K320','K322','K325','K328','K335','K336','K337','P313'],
  Kf:['119','K117','K120','K121','P122','P123','P124']
}
// Second names in brackets, as far as the photographs can be read.
const seconds:Record<string,string>={
  P124:'삼육대학교',P135:'제이드가든',P136:'엘리시안강촌',P140:'한림대',K333:'서영대학교',K334:'두원대학'
}

function hung(line:Line,st:Platform):Panel|undefined{
  const s=st.stop,no=+s.code,north=line.code==='Kc'||line.code==='Kf'
  // Oksu has its own enamel boards.
  if(north?s.code==='K114':line.code!=='K4'||!(no>=443&&no<=456))return
  // The older boards leave the station number as an open ring.
  const open=north?!discs[line.code].includes(s.code):no===443||no===453
  const green='#1f9c86',second=north?seconds[s.code]:undefined
  return {width:2.4,height:.8,px:960,py:320,edge:0x53637a,
    paint(p:Ctx,side:number,prev?:Stop,next?:Stop){
      const reading=(v:Stop)=>(readings[v.name]??'').split(/\s+/)[0]
      const ring=(v:string,x:number,y:number,r:number,tint:string,fill?:string)=>{
        p.beginPath();p.arc(x,y,r,0,Math.PI*2)
        if(fill){p.fillStyle=fill;p.fill()}
        p.strokeStyle=tint;p.lineWidth=2.4;p.stroke()
        text(p,v,x,y+1,r*.82,r*1.6,tint,600,true)
      }
      const spaced=(v:string,gap:string)=>v.length===2?v.split('').join(gap):v
      p.fillStyle=north?'#1a55ad':'#134a9f';p.fillRect(0,0,960,320)
      // Names of four letters and more push the number to the left.
      const long=north&&s.name.length>3,y=second?58:74
      ring(s.code,long?290:318,y-2,38,white,open?undefined:north?green:'#3aa3d6')
      // Digital Media City is broken into two lines, here and beside its neighbours.
      if(s.name==='디지털미디어시티'){
        text(p,'디지털',500,45,58,330,white,700,true);text(p,'미디어시티',500,107,58,330,white,700,true)
      }else text(p,spaced(s.name,'  '),long?500:486,y,second?78:long?74:92,long?330:236,white,700,true)
      if(second)text(p,'('+second+')',480,117,34,240,white,600,true)
      text(p,s.en,452,second?161:160,second?35:41,232,white,600,true)
      text(p,reading(s),624,160,second?29:34,96,white,500,true)
      for(const [stop,o] of [[prev,-side],[next,side]] as const){
        if(!stop)continue
        const x=480+o*352,tint=stop===next?white:'#5f83bb'
        // Green discs stand before the neighbour's name, open rings above it.
        const beside=north&&!open
        if(beside)ring(stop.code,x-76,100,24,tint,stop===next?green:'#19688f')
        else ring(stop.code,x,64,24,tint)
        if(stop.name==='디지털미디어시티'){
          const at=beside?x+22:x
          text(p,'디지털',at,beside?84:103,28,138,tint,700,true);text(p,'미디어시티',at,beside?118:133,28,138,tint,700,true)
        }else text(p,spaced(stop.name,' '),beside?x+22:x,beside?102:116,46,beside?138:166,tint,700,true)
        text(p,stop.en,x-(reading(stop)?28:0),160,23,112,tint,500,true)
        text(p,reading(stop),x+58,160,20,54,tint,500,true)
      }
      p.save();p.translate(480,207);p.scale(side,1);p.fillStyle='#f0b323'
      p.fill(new Path2D(next?'M-456 0H456L412 48H384L406 17H-456Z':'M-456 0H456V17H-456Z'));p.restore()
      p.save();p.translate(480,272);p.transform(1,0,-.21,1,0,0)
      p.font='italic 900 42px Arial';p.fillStyle=white;p.textAlign='center';p.textBaseline='middle'
      p.fillText('KORAIL',0,0,190);p.restore()
    }}
}
