// Speed and signalling displays beside the train monitors. Sources are listed
// in docs/seoul-tgis.md. Dials keep their shape on the glass: the texture is
// 512×340 while each desk has its own width of screen, so `squash` is the
// ratio by which a circle has to be flattened here.
import {rect} from './passenger-art.ts'
import {box,cabTime,dot,handle,line,ring,text} from './tgis.ts'

type Ctx=CanvasRenderingContext2D
const white='#f2f5f5'
export interface SpeedState{
  speed:number;limit:number;notch:number;left:number;right:number
  remaining:number;ato?:boolean;now?:number;number:string;next:string;squash:number
}
/** The distance to the stop as the displays show it, so that a change that
 * cannot be seen does not draw them again. */
export function shownDistance(m:number){
  const step=m>=1000?50:m>=100?10:1
  return Math.max(0,Math.round(m/step)*step)
}
const opened=(s:SpeedState)=>s.left>.01||s.right>.01
const segments=[63,6,91,79,102,109,125,7,127,111]
/** Seven-segment figures, right aligned in `count` places. */
export function digits(p:Ctx,n:number,count:number,x:number,y:number,w:number,h:number,on:string,off:string,t=3){
  const s=String(Math.round(n)).padStart(count,' ')
  for(let i=0;i<count;i++){
    const u=x+i*w*1.35,m=s[i]===' '?0:segments[Number(s[i])],c=h/2
    ;[[2,0,w-2,0],[w,2,w,c-2],[w,c+2,w,h-2],[2,h,w-2,h],[0,c+2,0,h-2],[0,2,0,c-2],[2,c,w-2,c]].forEach(([a,b,d,e],j)=>
      line(p,m&1<<j?on:off,t,u+a,y+b,u+d,y+e))
  }
}
function spun(p:Ctx,cx:number,cy:number,squash:number,draw:()=>void){
  p.save();p.translate(cx,cy);p.scale(1,squash);draw();p.restore()
}
const polar=(a:number,r:number)=>[Math.cos(a)*r,Math.sin(a)*r]
function doorMark(p:Ctx,x:number,y:number,open:boolean,c:string){
  p.fillStyle=c
  for(const d of [-1,1]){
    p.beginPath();p.moveTo(x+d*20,y);p.lineTo(x+d*13,y-7);p.lineTo(x+d*13,y+7);p.closePath();p.fill()
    p.fillRect(x+d*(open?9:5)-3,y-8,6,16)
  }
}

/** Line 2: the pale ATP display, photographed on set 279. */
export function paleSpeed(p:Ctx,s:SpeedState){
  const cyan='#19d8b8',ink='#22282c'
  rect(p,0,0,512,340,'#b4c0c6')
  box(p,4,4,276,244,'#7f8b91','#dfe7ea',2);rect(p,0,256,512,84,'#f1f5f4')
  spun(p,142,132,s.squash,()=>{
    const at=(v:number)=>Math.PI*(.83+Math.min(v,100)/100*1.34)
    ring(p,0,0,128,'#8d9aa1',9,at(0),at(100))
    if(s.limit)ring(p,0,0,128,'#e8402f',9,at(s.limit)-.03,at(s.limit)+.03)
    for(let v=0;v<=100;v+=10){
      const major=v%20===0,a=at(v)
      line(p,ink,major?2.5:1.5,...polar(a,122),...polar(a,major?106:113))
      if(major&&v){const [x,y]=polar(a,86);text(p,String(v),x,y,20,ink,48,'center',500)}
    }
    const a=at(s.speed),[x,y]=polar(a,111),[u,v]=polar(a+Math.PI/2,6)
    p.beginPath();p.moveTo(u,v);p.lineTo(x*.88+u,y*.88+v);p.lineTo(x,y);p.lineTo(x*.88-u,y*.88-v);p.lineTo(-u,-v);p.closePath()
    p.fillStyle='#ffe81c';p.fill();p.strokeStyle='#7a7420';p.lineWidth=1.5;p.stroke()
    dot(p,0,0,19,'#30363a')
  })
  text(p,Math.round(s.speed)+' km/h',142,220,21,ink,130)
  box(p,290,6,40,24,'#6d797f',cyan,2);text(p,s.limit?String(s.limit):'-',310,19,17,ink,36);text(p,'km/h',350,19,11,ink)
  // Distance to the stopping point on the logarithmic scale of the real display.
  box(p,292,36,24,208,'#6d797f','#f6f9f9',2)
  const at=(m:number)=>241-202*Math.log(Math.max(1,Math.min(750,m)))/Math.log(750)
  for(const m of [750,500,200,100,50,20,10,5,2,1]){line(p,ink,1.5,318,at(m),324,at(m));text(p,String(m),328,at(m),m===500?10:11,ink,30,'left')}
  if(Number.isFinite(s.remaining))rect(p,296,at(s.remaining),16,242-at(s.remaining),'#3a4348')
  for(let i=0;i<10;i++)box(p,364+i%2*73,5+Math.floor(i/2)*49,70,45,'#6d797f',i===5&&opened(s)?'#ffd23a':cyan,2)
  text(p,s.ato?'ATO':'수동',399,28,19,ink,62);text(p,'Y',472,28,20,ink)
  doorMark(p,399,126,opened(s),'#1c3a38')
  text(p,handle(s.notch),472,126,21,ink,62)
  if(s.limit&&s.speed>s.limit+.4)text(p,'속도초과',399,175,16,'#c6281c',64)
  if(s.now!==undefined)text(p,cabTime(s.now),16,280,23,ink,120,'left')
  text(p,'Ver. 1.0.0',16,318,13,'#5d686d',90,'left')
  text(p,'Destination No',150,280,14,ink,110,'left');box(p,268,268,116,22,'#7d888d','#fff');text(p,s.next,378,280,13,ink,106,'right')
  text(p,'Trip No.',150,308,14,ink,90,'left');box(p,268,297,116,22,'#7d888d','#fff');text(p,s.number,378,309,13,ink,106,'right')
  box(p,424,272,74,46,'#7d888d','#f8fbfa',2);text(p,'MENU',461,296,17,ink,66)
}

/** Lines 3 to 5: a dark dial with the figure in the middle, as on set 307. */
export function darkSpeed(p:Ctx,s:SpeedState){
  const cream='#e8dcae'
  rect(p,0,0,512,340,'#101318')
  spun(p,256,158,s.squash,()=>{
    const at=(v:number)=>Math.PI*(.75+Math.min(v,120)/80)
    ring(p,0,0,172,cream,3,at(0),at(120))
    if(s.limit)ring(p,0,0,164,'#d8402f',7,at(s.limit),at(120))
    ring(p,0,0,164,'#59c25a',7,at(0),at(Math.min(s.speed,s.limit||120)))
    for(let v=0;v<=120;v+=5){
      const major=v%20===0,a=at(v)
      line(p,cream,major?4:v%10?1.5:2.5,...polar(a,158),...polar(a,major?136:146))
      if(major){const [x,y]=polar(a,113);text(p,String(v),x,y,21,cream,50)}
    }
    line(p,'#f0a53a',6,...polar(at(s.speed),70),...polar(at(s.speed),154))
    text(p,String(Math.round(s.speed)),0,4,66,s.limit&&s.speed>s.limit+.4?'#ff5a40':'#f5f2e4',120)
    text(p,'km/h',0,52,17,cream)
  })
  const lamp=(x:number,name:string,on:boolean,c:string)=>{box(p,x,298,92,32,'#77796f',on?c:'#1b1e22',2);text(p,name,x+46,315,17,on?'#10140f':'#8d9084',84)}
  lamp(14,s.ato?'ATO':'수동',true,'#7cc65a');lamp(112,'제한 '+(s.limit||'-'),true,'#d8c45a')
  lamp(308,'출입문',opened(s),'#f0c13a');lamp(406,handle(s.notch),s.notch!==0,s.notch<0?'#f0a53a':'#7cc65a')
}

/** Lines 6 to 8: LED segments around a red figure, with a lamp at each code. */
export function arcSpeed(p:Ctx,s:SpeedState){
  rect(p,0,0,512,340,'#17191d')
  spun(p,256,176,s.squash,()=>{
    const at=(v:number)=>Math.PI*(.7+Math.min(v,100)/100*1.6)
    ring(p,0,0,164,'#c9c9c2',1.5,at(0),at(100));ring(p,0,0,144,'#c9c9c2',1.5,at(0),at(100))
    for(let v=0;v<100;v+=2)ring(p,0,0,154,v<Math.round(s.speed)?'#ff5a36':'#2a2526',16,at(v)+.008,at(v+2)-.008)
    for(let v=0;v<=100;v+=10){
      const a=at(v)
      line(p,'#d9d9d2',2,...polar(a,144),...polar(a,132))
      const [x,y]=polar(a,112);text(p,String(v),x,y,17,'#d9d9d2',40)
      if(v<20)continue
      const [u,w]=polar(a,185),on=s.limit===v||s.limit>v-10&&s.limit<v
      dot(p,u,w,10,on?'#ffc24a':'#3a3c40');ring(p,u,w,10,'#a8a9a4',1.5)
    }
    box(p,-58,-46,116,76,'#b9b9b2','#120b0c',2);digits(p,s.speed,2,-33,-33,28,50,'#ff3b2c','#2b1215',7)
    text(p,'Km/h',0,46,17,'#d9d9d2')
    // The six legends below the figure are dark unless their state holds.
    ;[['ATO',!!s.ato],['수동',!s.ato],['역행',s.notch>0],['제동',s.notch<0],['출입문',opened(s)],['비상',s.notch===-9]].forEach(([name,on],i)=>{
      const x=-50+i%2*52,y=60+Math.floor(i/2)*22
      box(p,x,y,48,19,'#8b8c88',on?i===5?'#e23a2a':i===4?'#ffc24a':'#4fbf63':'#1d1f23',1.5)
      text(p,name as string,x+24,y+10,12.5,on?'#0d120e':'#8b8c88',44)
    })
  })
}

/** Line 9 and, with blue figures, the Shinbundang line. */
export function aduSpeed(p:Ctx,s:SpeedState,blue:boolean){
  const amber=blue?'#ff9a2e':'#e8dc3a',grey='#8b8d90'
  rect(p,0,0,512,340,'#0b0c0e')
  const legend=(name:string,x:number,y:number)=>text(p,name,x,y,12.5,'#c9cbcc',84)
  legend('운전모드',52,12);box(p,10,22,84,28,grey,'#17150c');text(p,s.ato?'AUTO':'MCS',52,37,22,'#dcf03a',78)
  legend('출입문',146,12);box(p,106,22,80,28,grey,'#17181b');doorMark(p,146,36,opened(s),opened(s)?'#ffc23a':'#33d6a0')
  legend('목표거리',52,62);box(p,10,72,84,28,grey,'#17150c')
  text(p,Number.isFinite(s.remaining)?String(Math.round(s.remaining/10)*10):'----',52,87,21,'#dcf03a',78)
  legend('PSD',146,62);box(p,106,72,80,28,grey,'#17181b');doorMark(p,146,86,opened(s),opened(s)?'#ffc23a':'#33d6a0')
  ;[['ATC 1',true],['ATC 2',false],['정차',s.speed<.5],['ATO',!!s.ato],['역행',s.notch>0],['제동',s.notch<0],['속도초과',s.limit>0&&s.speed>s.limit+.4],
    ['비상제동',s.notch===-9]].forEach(([name,on],i)=>{
    const x=10+i%2*92,y=112+Math.floor(i/2)*36
    box(p,x,y,84,29,grey,on?i>=6?'#ff4a38':i===5?'#ffc23a':'#45e58c':'#2a2c30');text(p,name as string,x+42,y+15,14.5,on?'#10231a':'#9b9da0',78)
  })
  box(p,10,262,176,24,grey,'#1a190c');text(p,s.next,98,275,16,'#dcf03a',166)
  spun(p,352,172,s.squash,()=>{
    const max=blue?120:100,at=(v:number)=>Math.PI*(.68+Math.min(v,max)/max*1.64)
    ring(p,0,0,122,'#3c4045',17,at(0),at(max));ring(p,0,0,131,'#a6a9ab',1.5,at(0),at(max));ring(p,0,0,113,'#a6a9ab',1.5,at(0),at(max))
    if(s.speed>.2)ring(p,0,0,122,'#f4e9f4',14,at(0),at(s.speed))
    if(s.limit)line(p,'#ff3d4a',5,...polar(at(s.limit),109),...polar(at(s.limit),136))
    for(let v=0;v<=max;v+=10){const [x,y]=polar(at(v),149);text(p,String(v),x,y,14,amber,34)}
    text(p,'목표속도',0,-74,12,'#c9cbcc');box(p,-38,-64,76,34,grey,'#170f12');digits(p,s.limit,3,-27,-58,13,22,'#ff4a5c','#33181e',3.5)
    text(p,'현재속도',0,-19,12,'#c9cbcc');box(p,-38,-9,76,34,grey,'#0e1514');digits(p,s.speed,3,-27,-3,13,22,blue?'#4a7dff':'#36e08a',blue?'#161d38':'#11291f',3.5)
    text(p,'Km/h',0,35,12,'#c9cbcc')
    box(p,-36,45,72,24,grey,'#1c0d10');text(p,s.notch===-9?'EMG':handle(s.notch),0,58,18,'#ff4a5c',64)
    box(p,-36,76,72,24,grey,'#17150c');text(p,s.number,0,89,17,'#dcf03a',66)
  })
  if(s.now!==undefined)text(p,cabTime(s.now),98,312,21,'#c9cbcc',130)
}

/** Incheon 2: the driverless display of the CBTC, filmed in regular service. */
export function driverlessSpeed(p:Ctx,s:SpeedState){
  const grid='#2f3ca8',lime='#a8f03a'
  rect(p,0,0,512,340,'#101116')
  for(const x of [96,404])line(p,grid,2,x,0,x,340)
  line(p,grid,2,0,46,512,46);line(p,grid,2,0,268,404,268);line(p,grid,2,96,304,404,304);line(p,grid,2,178,0,178,46);line(p,grid,2,300,0,300,46)
  for(const y of [92,138,176,226])line(p,grid,2,404,y,512,y)
  text(p,'Docking Status',6,11,12,white,88,'left');text(p,s.speed<.5&&s.remaining<1?'Docked':'not Docked',50,31,15,s.speed<.5&&s.remaining<1?lime:'#ff4a3a',88)
  text(p,'Dwell Time',102,11,12,white,72,'left');text(p,opened(s)?'Open':'0 sec',138,31,16,white,72)
  text(p,'Train Length',306,11,12,white,90,'left');text(p,'2-Car',352,31,18,white,84)
  text(p,'ATP',412,11,12,white,60,'left');text(p,'Forward',462,31,17,'#c9ccd4',92)
  text(p,'Target Point',6,57,12,white,84,'left');text(p,Number.isFinite(s.remaining)?Math.round(s.remaining)+' m':'-',90,74,15,'#ffd23a',80,'right')
  const marks=[1000,500,400,300,200,50,0],at=(m:number)=>258-164*Math.sqrt(Math.min(1000,Math.max(0,m))/1000)
  for(const m of marks){text(p,String(m),46,at(m),12.5,white,40,'right');line(p,white,2,50,at(m),60,at(m))}
  if(Number.isFinite(s.remaining))rect(p,68,at(s.remaining),14,258-at(s.remaining),white)
  if(s.now!==undefined)text(p,cabTime(s.now),48,322,16,white,88)
  spun(p,250,158,s.squash,()=>{
    p.scale(.9,.9)
    const a=(v:number)=>Math.PI*(.75+Math.min(v,120)/80)
    for(let v=0;v<=120;v+=10){
      const major=v%20===0
      line(p,white,major?2.5:2,...polar(a(v),major?84:90),...polar(a(v),102))
      if(major&&v){const [x,y]=polar(a(v),66);text(p,String(v),x,y,17,white,34)}
    }
    if(s.limit){ring(p,0,0,116,s.speed>s.limit+.4?'#ff4a3a':'#ffc23a',8,a(0),a(s.limit));line(p,'#fff',5,...polar(a(s.limit),104),...polar(a(s.limit),120))}
    line(p,white,8,0,0,...polar(a(s.speed),62));line(p,white,3,...polar(a(s.speed),60),...polar(a(s.speed),84))
    dot(p,0,0,26,white);text(p,String(Math.round(s.speed)),0,1,24,'#101116',44)
  })
  box(p,186,240,128,24,grid,'#101116',2);text(p,s.ato?'Driverless':'Manual',250,253,17,lime,118)
  text(p,s.notch===-9?'Emergency brake':handle(s.notch),110,287,16,s.notch===-9?'#ff4a3a':white,280,'left')
  text(p,'Next Platform',410,57,12,white,98,'left');text(p,s.next,458,77,16,white,100)
  text(p,'Trip No.',410,103,12,white,98,'left');text(p,s.number,458,123,16,white,100)
  for(const [i,name] of ['PSD','Train Door'].entries()){
    const y=i?186:148
    text(p,name,410,y,12,white,98,'left')
    for(const [j,side] of [s.left,s.right].entries()){
      const x=j?470:424;text(p,j?'R':'L',j?502:416,y+17,13,white)
      for(const d of [0,9])rect(p,x+d,y+9,8,15,side>.01?'#ffc23a':lime)
    }
  }
  ;['TCMS','VOBC 1','VOBC 2'].forEach((name,i)=>text(p,name,458,240+i*22,16,lime,96))
  rect(p,410,304,98,32,'#c4c5e4');text(p,'Setup',459,321,16,'#26283c')
}

/** GTX-A: the ERTMS arrangement, with a planning area on the right. */
export function expressSpeed(p:Ctx,s:SpeedState,width=512,max=200){
  const grey='#c9ccd2',k=width/512
  rect(p,0,0,width,340,'#0e1016')
  p.save();p.scale(k,1)
  const bar=(m:number)=>170*Math.sqrt(Math.min(4000,Math.max(0,m))/4000)
  if(Number.isFinite(s.remaining)){
    text(p,s.remaining>=1000?(s.remaining/1000).toFixed(1)+'k':String(Math.round(s.remaining)),30,74,15,grey,54)
    rect(p,30,260-bar(s.remaining),13,bar(s.remaining),grey)
    for(let i=0;i<=10;i++)line(p,grey,i%5?1:2.5,i%5?18:12,260-17*i,24,260-17*i)
  }
  spun(p,152,156,s.squash,()=>{
    p.scale(.88,.88)
    const at=(v:number)=>Math.PI*(.8+Math.min(v,max)/max*1.4),step=max>150?50:30
    for(let v=0;v<=max;v+=10){
      const major=v%step===0
      line(p,grey,major?2.5:1.5,...polar(at(v),major?92:102),...polar(at(v),112))
      if(major){const [x,y]=polar(at(v),76);text(p,String(v),x,y,17,grey,44)}
    }
    const over=s.limit>0&&s.speed>s.limit+.4
    ring(p,0,0,122,over?'#e8782a':'#9aa0a8',9,at(0),at(s.limit||max))
    if(s.limit){const a=at(s.limit);line(p,grey,6,...polar(a,108),...polar(a,127))}
    const c=over?'#e8782a':'#dfe1e4'
    line(p,c,9,0,0,...polar(at(s.speed),62));line(p,c,3.5,...polar(at(s.speed),60),...polar(at(s.speed),100))
    dot(p,0,0,30,c);text(p,String(Math.round(s.speed)),0,1,28,'#15171c',52)
  })
  box(p,116,262,72,28,'#6d727b','#171a21');text(p,handle(s.notch),152,277,19,s.notch<0?'#ffc23a':grey,66)
  text(p,s.ato?'ATO':'FS',222,277,18,grey,56)
  // Planning area: the way ahead up to the stopping point.
  rect(p,330,14,8,236,grey);rect(p,340,14,92,236,'#28306e')
  if(Number.isFinite(s.remaining))rect(p,340,250-1.36*bar(s.remaining),92,1.36*bar(s.remaining),'#4150b8')
  for(const m of [4000,2000,1000,500,0]){const y=250-1.36*bar(m);line(p,grey,m%4000?1:2.5,290,y,328,y);text(p,String(m),286,y,13,grey,40,'right')}
  ;['Main','Override','Data','Special','Setup'].forEach((name,i)=>{box(p,440,6+i*50,70,47,'#3c4148','#13161c');text(p,name,475,30+i*50,14,grey,64)})
  line(p,'#3c4148',1.5,0,298,512,298)
  text(p,s.next,10,317,17,grey,170,'left');doorMark(p,250,317,s.left>.01||s.right>.01,s.left>.01||s.right>.01?'#ffc23a':'#7cc65a')
  if(s.now!==undefined)text(p,cabTime(s.now),500,317,18,grey,130,'right')
  p.restore()
}

export type Dial='pale'|'dark'|'arc'|'adu'|'adu-blue'|'driverless'|'express'
/** Trains without a photograph of the display keep the common dial. */
export function dialOf(code:string):Dial|undefined{
  switch(code){
    case 'K2':return 'pale'
    case 'K3':case 'K4':case 'K5':return 'dark'
    case 'K6':case 'K7':case 'K8':return 'arc'
    case 'K9':return 'adu'
    case 'Kg':return 'adu-blue'
    case 'Kb':return 'driverless'
    case 'Ko':return 'express'
  }
}
export function trainSpeed(p:Ctx,kind:Dial,s:SpeedState){
  switch(kind){
    case 'pale':return paleSpeed(p,s)
    case 'dark':return darkSpeed(p,s)
    case 'arc':return arcSpeed(p,s)
    case 'adu':return aduSpeed(p,s,false)
    case 'adu-blue':return aduSpeed(p,s,true)
    case 'driverless':return driverlessSpeed(p,s)
    case 'express':return expressSpeed(p,s)
  }
}
