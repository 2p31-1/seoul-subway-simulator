import type {BrakeBlend} from '../seoul/brake-blend.ts'
import type {TrainSpec} from './fleet.ts'
import type {Rect} from './geometry.ts'

// AREX 223. The left and right TCMS pages flank a smaller, hard-key DMI.
// Reuse the entire 1024×340 cab strip of the existing display texture.
const widths=[340,344,340]
const offsets=[0,340,684]
export const airportScreens:Rect[]=widths.map((w,i)=>[(offsets[i]+2)/1152,2/628,(w-4)/1152,336/628])
type Ctx=CanvasRenderingContext2D
const white='#ebecf5',green='#94ef56',yellow='#f8db42',cyan='#61c4db'
function label(c:Ctx,s:string|number,x:number,y:number,size:number,ink=white,width?:number){
  c.fillStyle=ink
  c.font='600 '+size+'px "Noto Sans KR", "Apple SD Gothic Neo", sans-serif'
  c.fillText(String(s),x,y,width)
}
function rect(c:Ctx,x:number,y:number,w:number,h:number,color:string){
  c.fillStyle=color
  c.fillRect(x,y,w,h)
}
function line(c:Ctx,x:number,y:number,u:number,v:number,ink:string,width=1){
  c.strokeStyle=ink;c.lineWidth=width
  c.beginPath();c.moveTo(x,y);c.lineTo(u,v);c.stroke()
}

function dmi(c:Ctx,speed:number,limit:number,handle:string,doors:string,next:string,atStation:boolean){
  const over=limit>0&&Math.round(speed)>limit
  const colour=over?'#ff4c2e':'#f0373c'
  rect(c,0,0,344,340,'#0d2546')
  rect(c,7,7,30,32,colour)
  label(c,'운전',22,24,12)
  label(c,limit>0?'제한  '+Math.round(limit)+'  km/h':'km/h',271,25,15)
  // Blue speed field, red hand and white numeric hub on the centre display.
  const polar=(v:number,r:number)=>{
    const angle=Math.PI*(.75+1.5*Math.min(1,v/140))
    return [122+r*Math.cos(angle),124+r*Math.sin(angle)]
  }
  for(let n=0;n<=140;n+=10){
    const [x,y]=polar(n,82),[i,j]=polar(n,n%20?78:74)
    line(c,x,y,i,j,'#68819f',1.5)
    if(n%20===0){
      const [u,v]=polar(n,94)
      label(c,n,u,v,13,'#a5bed8')
    }
  }
  if(limit>0){
    const [x,y]=polar(limit,82),[u,v]=polar(limit,65)
    line(c,x,y,u,v,yellow,5)
  }
  const [u,v]=polar(speed,79)
  line(c,122,124,u,v,colour,6)
  c.beginPath();c.arc(122,124,28,0,Math.PI*2)
  c.fillStyle='#13213a';c.fill()
  c.strokeStyle=colour;c.lineWidth=4;c.stroke()
  label(c,Math.round(speed),122,125,30)
  label(c,'km/h',122,170,15)
  label(c,handle,287,186,30,yellow)
  label(c,'속도',284,91,14,'#b5cee6')
  label(c,over?'초과':'정상',284,114,20,over?'#ff7056':green)
  rect(c,7,229,223,83,'#abc1cd')
  rect(c,9,231,219,79,'#122039')
  label(c,atStation?'정차역':'다음 역',49,253,16)
  label(c,next||'—',149,253,20,white,139)
  label(c,'출입문',49,289,16)
  label(c,doors,148,289,18,doors==='닫힘'?white:yellow)
  label(c,'AREX',286,269,17)
  rect(c,0,315,344,25,'#25578d')
  for(let i=0;i<6;i++)label(c,['◀','▶','△','▽','×','↵'][i],27+i*58,327,17)
}

// AREX films PnVALjQA0xU (01:58) and Rr-qd-bRdO8 (02:36) show alternating
// summary and bar pages. Fine legends and graduations are simulator values.
export function airportDisplay(c:Ctx,f:TrainSpec,speed:number,limit:number,notch:number,left:number,right:number,next:string,atStation:boolean,brakes?:BrakeBlend){
  const handle=notch<=-9?'EB':notch<0?'B'+(-notch):notch>0?'P'+notch:'N'
  const doors=left>.01?(right>.01?'양쪽 열림':'왼쪽 열림'):right>.01?'오른쪽 열림':'닫힘'
  const carWidth=219/f.count
  c.save()
  c.beginPath();c.rect(0,0,1024,340);c.clip()
  c.textAlign='center';c.textBaseline='middle'
  c.save();c.translate(offsets[1],0)
  dmi(c,speed,limit,handle,doors,next,atStation)
  c.restore()
  for(const panel of [0,2]){
    c.save();c.translate(offsets[panel],0)
    rect(c,0,0,340,340,'#222432')
    rect(c,4,4,332,48,cyan)
    rect(c,5,5,56,46,'#207fc0')
    label(c,handle==='EB'?'비상':'일반',33,28,20)
    rect(c,63,5,272,46,'#242833')
    for(const x of [170,247])line(c,x,5,x,51,cyan,1.5)
    label(c,panel?'제동 상태':'종합 정보',117,17,15)
    label(c,'차량 '+f.number,117,39,15,yellow)
    label(c,'속도',209,17,13)
    label(c,Math.round(speed),209,39,17)
    label(c,'운전 지령',292,17,13)
    label(c,handle,292,39,17)
    label(c,'◀',44,74,15,yellow)
    for(let i=0;i<f.count;i++){
      const x=57+i*carWidth,w=carWidth-2,mid=x+w*.5
      const car=brakes?.cars[i]
      rect(c,x,68,w,19,'#dcdde1')
      rect(c,x+2,65,w-4,4,'#a4b4ba')
      label(c,i+1,mid,78,15,'#152134')
      for(let j=0;j<f.doors.length;j++){
        const u=x+2+j*(w-3)/f.doors.length
        rect(c,u,59,5,5,left>.01?yellow:green)
        rect(c,u,90,5,5,right>.01?yellow:green)
      }
      if(!panel){
        const rows=[left>.01?'열림':'닫힘',right>.01?'열림':'닫힘',
          car?Math.round(car.bc):'—',car?Math.round(car.mr):'—',car?.motor?Math.round(car.regen*100):'—']
        rows.forEach((v,r)=>label(c,v,mid,118+30*r,15,v==='열림'?yellow:white,w-1))
      }else if(car){
        rect(c,mid-7,110,14,59,'#363c4a')
        rect(c,mid-7,169,14,-59*car.mr/1000,yellow)
        label(c,Math.round(car.mr),mid,180,14,green)
        rect(c,mid-7,203,14,47,'#363c4a')
        rect(c,mid-7,250,14,-47*car.bc/500,green)
        label(c,Math.round(car.bc),mid,262,14,green)
      }
    }
    if(panel){
      for(const [i,name] of ['MR','BC'].entries()){
        const y=i?250:169
        line(c,54,y,285,y,green)
        label(c,name,29,y-33,15,yellow)
        label(c,'kPa',29,y-14,13)
        if(!brakes)label(c,'—',170,y-28,16)
      }
    }else{
      for(const [i,name] of ['좌측문','우측문','BC','MR','회생'].entries()){
        label(c,name,29,118+30*i,14)
        line(c,55,133+30*i,277,133+30*i,'#424957')
      }
      label(c,'kPa',307,178,13)
      label(c,'kPa',307,208,13)
      label(c,'%',307,238,13)
    }
    rect(c,0,278,340,24,'#97db56')
    label(c,(atStation?'정차  ':'다음  ')+next+'     출입문 '+doors,170,290,15,'#132429',325)
    for(let i=0;i<5;i++){
      rect(c,2+i*68,304,64,33,i===panel?'#485e35':'#215e97')
      label(c,['종합','기기','제동','출입문','안내'][i],34+i*68,321,16)
    }
    c.restore()
  }
  c.restore()
}
