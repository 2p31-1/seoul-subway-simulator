// The end-wall accessibility strip, maternity badge and floor vinyl are
// different prints. Photos: https://news.seoul.go.kr/traffic/archives/27958
// https://mediahub.seoul.go.kr/archives/894957 and /archives/2003699.
// 7119 has two separate prohibition discs on the sliding leaves. All
// symbols below are drawn in the print atlas, without system emoji.
type Ctx=CanvasRenderingContext2D
type Region=[number,number,number,number]
type Paint=(w:number,h:number)=>void
type Draw=(p:Ctx,region:Region,bg:string,paint:Paint)=>void
const dark='#222827',white='#fafaf7',red='#b82228',pink='#cf3476'
function label(p:Ctx,msg:string,x:number,y:number,size:number,fill=white,width=920,weight=720){
  p.fillStyle=fill
  p.font=weight+' '+size+'px "Korail","Seoul","Apple SD Gothic Neo","Noto Sans KR",sans-serif'
  p.fillText(msg,x,y,width)
}
function box(p:Ctx,x:number,y:number,w:number,h:number,fill:string,r=0){
  p.fillStyle=fill
  if(!r){p.fillRect(x,y,w,h);return}
  p.beginPath();p.roundRect(x,y,w,h,r);p.fill()
}
function dot(p:Ctx,x:number,y:number,r:number,fill:string){
  p.fillStyle=fill;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fill()
}
function stroke(p:Ctx,fill:string,w:number,...xy:number[]){
  p.strokeStyle=fill;p.lineWidth=w;p.lineCap='round';p.lineJoin='round'
  p.beginPath();p.moveTo(xy[0],xy[1])
  for(let i=2;i<xy.length;i+=2)p.lineTo(xy[i],xy[i+1])
  p.stroke()
}
function arc(p:Ctx,x:number,y:number,r:number,a:number,b:number,w:number,tint:string){
  p.lineWidth=w;p.strokeStyle=tint;p.beginPath();p.arc(x,y,r,a,b);p.stroke()
}

function prohibition(p:Ctx,lean:boolean){
  dot(p,100,100,96,red);dot(p,100,100,84,white)
  if(lean){
    stroke(p,dark,7,139,39,139,160)
    dot(p,108,57,13,dark)
    stroke(p,dark,19,112,81,88,115)
    stroke(p,dark,12,116,83,119,108,129,116)
    stroke(p,dark,12,92,112,89,151,70,154)
    stroke(p,dark,12,88,113,60,127,51,151)
  }else{
    box(p,72,73,65,68,dark,22)
    box(p,91,121,40,42,dark,4)
    for(let i=0;i<4;i++){
      const x=79+i*17
      stroke(p,dark,13,x,90,x+(i-1)*2,[51,36,44,61][i])
    }
    stroke(p,dark,16,91,123,53,90)
  }
  stroke(p,red,13,36,36,164,164)
}

// 100 × 100 pictograms. Each is usable on the wall strip and the AREX
// car-by-car facilities diagram without fonts or web image requests.
function person(p:Ctx,kind:number){
  if(kind===4){
    arc(p,42,65,25,.18,4.41,7,white)
    dot(p,40,16,8,white)
    stroke(p,white,8,41,30,44,54,67,54,77,75,85,72)
    stroke(p,white,6,41,41,61,41)
    return
  }
  // Seat, head and torso.
  stroke(p,white,5,20,39,20,71,51,71)
  dot(p,38,16,8,white)
  stroke(p,white,15,36,32,35,58)
  stroke(p,white,10,36,60,60,60,60,88)
  if(kind===0){
    stroke(p,white,7,37,34,54,46,69,43)
    stroke(p,white,4,68,43,77,43,77,92)
  }else if(kind===1){
    stroke(p,white,7,37,33,49,43,57,31)
    stroke(p,white,6,58,60,75,79)
    stroke(p,white,4,74,30,81,90)
    stroke(p,white,5,67,31,82,29)
  }else if(kind===2){
    dot(p,62,27,6.5,white)
    stroke(p,white,7,38,39,52,49,66,40)
    stroke(p,white,7,59,39,55,48,72,56)
  }else{
    dot(p,47,47,13,white)
    stroke(p,white,6,35,32,46,40)
  }
}
// https://commons.wikimedia.org/wiki/File:Designated_seats_for_pregnant_women_of_Seoul_Metro_Line_1_in_2018.jpg
// https://centers.ibs.re.kr/img/living_en/transport/subway-preg-sign-seoul-blue-sm.jpg
function maternity(p:Ctx){
  for(let y=0;y<372;y+=13)for(let x=(y%2)*9;x<372;x+=18){
    dot(p,x,y-4,1.1,'#be8c9e')
    stroke(p,'#be8c9e',1.3,x,y+5,x,y-1,x+2,y-1)
    arc(p,x+2,y+.5,1.5,-Math.PI/2,Math.PI/2,1.3,'#be8c9e')
  }
  dot(p,186,157,123,'#f5dce2')
  p.save();p.beginPath();p.arc(186,157,119,0,2*Math.PI);p.clip()
  const pinkChecks=['#c73470','#d95a92','#cd4d8c','#c23874','#e5669a','#b52464','#bd3577']
  for(let y=0;y<5;y++)for(let x=0;x<5;x++)box(p,66+x*48,37+y*48,49,49,pinkChecks[(3*x+2*y)%7])
  p.restore()
  const words='내일의 주인공을 맞이하는 핑크카펫'
  for(const [i,s] of [...words].entries()){
    p.save();p.translate(186,157);p.rotate(-1.21+i*2.42/(words.length-1))
    label(p,s,0,-101,12.6,white,12);p.restore()
  }
  box(p,51,199,234,39,'#ae1750',16)
  dot(p,61,226,12,'#ae1750')
  arc(p,61,226,7,0,1.77*Math.PI,2.5,'#f7bbd9')
  arc(p,176,92,12,0,2*Math.PI,7,white)
  stroke(p,white,8,150,112,134,130,150,147)
  stroke(p,white,9,176,194,176,118,195,118)
  arc(p,195,138,20,-Math.PI/2,Math.PI/2,9,white)
  stroke(p,white,9,195,158,176,158)
  label(p,'임산부 배려석',177,218,18,white,194)
  dot(p,285,183,26,white)
  label(p,'♥',285,185,25,pink)
}
function passengerCall(p:Ctx){
  box(p,2,2,220,89,red)
  label(p,'비상통화장치',112,32,33,white,206)
  label(p,'EMERGENCY CALL',112,68,20,white,205)
  box(p,8,99,88,158,red,6)
  stroke(p,white,19,43,140,38,157,45,181,65,199)
  stroke(p,white,24,38,137,48,133)
  stroke(p,white,24,66,199,72,192)
  label(p,'SOS',52,232,26)
  label(p,'승무원',158,125,24,dark,103)
  label(p,'통화용',158,158,24,dark,103)
  label(p,'Intercom',158,200,18,dark,106)
  label(p,'비상시 사용',112,287,27,red,201)
}

// Printed over the right-hand leaf of 9523, door 8. See the Sapyeong
// sequence at https://www.youtube.com/watch?v=YK4iWpAFJ-Y&t=59s
export function lineNineDoor(p:Ctx,number:string,door:number){
  label(p,'이 위치는',45,20,16,dark,72,550)
  label(p,number,115,18,26,dark,65,690)
  label(p,'호',157,20,16,dark,16)
  label(p,String(door),177,18,26,dark,18,690)
  label(p,'번 출입문입니다.',244,20,16,dark,111,550)
  stroke(p,'#8c9091',1.3,156,41,156,73)
  label(p,'고객지원센터',77,48,13,dark,136,510)
  label(p,'(TEL) 02-2656-0009',77,68,14,dark,140,580)
  label(p,'문자서비스',235,48,13,dark,134,510)
  label(p,'(SMS) 1544-4009',235,68,14,dark,137,580)
  dot(p,128,91,7,'#1e2b44')
  label(p,'9',128,91,11)
  label(p,'METRO9',165,91,11,'#1e2b44',53,800)
}

function equipment(p:Ctx,n:number,x:number,y:number,s:number){
  const colors=['#aa2126','#aa2126','#b72869','#183972','#242326','#203b6b','#b92328']
  p.save();p.translate(x,y);p.scale(s/100,s/100)
  box(p,0,0,100,100,colors[n],7)
  if(n===0){
    box(p,42,33,28,55,white,6)
    stroke(p,white,7,56,37,56,20,73,23)
    stroke(p,white,6,57,20,43,21,28,40,25,68)
  }else if(n===1){
    stroke(p,white,17,37,22,34,37,45,52,60,59)
    label(p,'SOS',50,80,24)
  }else if(n===2||n===3||n===4)person(p,n===2?3:n===3?4:0)
  else if(n===5){
    box(p,24,34,52,45,white,7)
    stroke(p,white,5,42,35,42,20,58,20,58,35)
    for(const x of [39,51,63])stroke(p,colors[n],4,x,42,x,71)
    for(const x of [33,67])dot(p,x,84,4,white)
  }else{
    for(const x of [32,68])stroke(p,white,7,x,16,x,85)
    for(const y of [28,49,70])stroke(p,white,6,32,y,68,y)
  }
  p.restore()
}

// 223 set: the car sequence skips 5 and 6. See the passenger's photo
// of the end-wall diagram at https://wmiraew.tistory.com/374
function airportFacilities(p:Ctx){
  const navy='#162343',blue='#185395'
  box(p,3,3,634,314,navy);box(p,6,6,628,308,white)
  box(p,9,9,622,44,navy)
  label(p,'열차 내 객실정보 안내',320,31,27)
  const numbers=[1,2,3,4,7,8]
  for(const [i,n] of numbers.entries()){
    const x=14+102*i
    label(p,n+'호차',x+51,68,16,navy)
    const end=!i||i===5
    if(end||i===3)box(p,x+28,76,48,7,'#6389b1',3)
    p.fillStyle=blue;p.beginPath()
    p.roundRect(x,81,102,22,[i===0?16:2,i===5?16:2,1,1]);p.fill()
    box(p,x+1,92,100,11,'#8bafcf')
    box(p,x+2,101,98,2,blue)
    for(let w=0;w<4;w++){
      const u=x+11+25*w
      for(const d of [0,4]){
        box(p,u+d,89,4,12,blue);box(p,u+d+1,90,2,9,white)
      }
      if(w<3)box(p,u+11,89,11,7,'#b7d2e3',1)
    }
    if(i!==5)box(p,x+101,108,1,135,'#63717b')
    for(const side of [0,1]){
      const end=i*2+side
      const items=[0,1,2]
      if(end>0&&end<11)items.push(side===1||end===10?3:5,4)
      if([3,5,7,9].includes(end))items.push(6)
      items.forEach((id,r)=>equipment(p,id,x+7+side*68,108+22*r,20))
    }
  }
  box(p,321,245,100,22,'#2585a2')
  label(p,'«   약냉방차   »',371,256,13)
  const items=['소화기','비상통화장치','임산부 배려석','휠체어석','교통약자석','짐 보관대','비상사다리']
  for(const [i,n] of [0,1,6,4,2,3,5].entries()){
    const x=27+i*84
    equipment(p,n,x,281,19)
    label(p,items[n],x+49,291,11,dark,58)
  }
}

// Right side of the gangway in car 2823. The small cabinet and maker
// plaques occupy the space between the printed map and the end plate.
function airportEnd(p:Ctx,sign:(key:string,bg:string,paint:Paint)=>void){
  const navy='#192c63',burgundy='#81182a',cream='#eee4b1'
  sign('maker','#c8c9c7',()=>{
    box(p,0,82,222,11,'#ece7d3')
    label(p,'2024',32,18,12,white)
    label(p,'HYUNDAI',124,34,16,navy,82)
    label(p,'Rotem',147,64,33,navy,107,830)
    stroke(p,burgundy,4,139,44,146,40)
  })
  sign('cctv',white,()=>{
    box(p,0,0,281,39,navy)
    label(p,'CCTV 설치안내',143,14,16)
    label(p,'CCTV Camera',143,29,10)
    const rows=[['목  적','고객 안전 · 질서 유지'],['촬영시간','24시간 연속 촬영'],['촬영범위','전동차 내부'],['관리주체','공항철도']]
    for(const [i,[key,value]] of rows.entries()){
      const y=41+i*33
      stroke(p,navy,1,4,y,277,y)
      label(p,key,46,y+17,15,dark,76)
      label(p,value,182,y+17,15,dark,176,560)
    }
    stroke(p,navy,1,88,36,88,172)
    stroke(p,navy,3,4,36,4,172,277,172,277,36)
  })
  sign('controller','#e9ebea',()=>{
    stroke(p,dark,3,6,6,216,6,216,112,6,112,6,6)
    label(p,'제어기 배전반',111,40,27,dark,184)
    label(p,'(CC, AMP)',111,81,23,dark,185)
  })
  sign('panto','#e4e3c5',()=>label(p,'PANTO',92,35,43,dark,161))
  for(const [i,id] of ['intercom','extinguisher'].entries())sign(id,cream,(w,h)=>{
    box(p,w*.6,3,w*.4,h-6,burgundy)
    label(p,i?'소화기 사용법':'비상인터폰 사용법',w*.3,28,24,dark,w*.55)
    label(p,i?'Fire extinguisher':'Emergency interphone',w*.3,60,13,dark,w*.55)
    stroke(p,dark,2,3,80,w*.6,80)
    equipment(p,i?0:1,w*.63,38,w*.34)
    label(p,i?'소화기':'비상통화',w*.8,184,26,white,w*.35)
    for(const [j,n] of (i?['소화기','보관 위치']:['통화 버튼','승무원 통화']).entries()){
      const y=118+j*77
      label(p,n,56,y-10,15,dark,94)
      label(p,(i?['Extinguisher','Location']:['Call button','Intercom'])[j],56,y+11,11,dark,91)
      if(i)equipment(p,0,113,y-23,44)
      else if(!j){
        dot(p,131,y-8,16,burgundy)
        stroke(p,dark,9,131,y-4,131,y+19)
        box(p,126,y+6,29,22,dark,6)
      }else{
        for(let k=0;k<9;k++)dot(p,117+(k%3)*5,y+Math.floor(k/3)*5,1.8,dark)
        for(const r of [9,15,21])arc(p,131,y+5,r,-.8,.8,2.5,burgundy)
      }
    }
  })
  sign('priorityFloor','#211f1e',()=>{
    for(const [i,icon] of [1,0,3,2].entries()){
      p.save();p.translate(5+i%2*77,7+Math.floor(i/2)*78);p.scale(.76,.76)
      person(p,icon);p.restore()
    }
    label(p,'교통약자석',81,179,24,white,147)
    label(p,'Priority Seat',81,205,18,white,147)
    label(p,'優先席     优先座位',81,226,12,white,142)
  })
}

export function passengerSigns(p:Ctx,a:Record<string,Region>,draw:Draw,code:string){
  const airport=code==='Ke',five=code==='K5'
  const sign=(key:string,bg:string,paint:Paint)=>draw(p,a[key],bg,paint)
  sign('doornote','#c5c5c3',(w,h)=>{
    p.scale(w/200,h/200);prohibition(p,false)
  })
  sign('lean','#c5c5c3',(w,h)=>{
    p.scale(w/200,h/200);prohibition(p,true)
  })
  sign('korail','#e4e4e0',(w,h)=>{
    p.translate(w/2,h/2);p.scale(w/640,h/154);p.transform(1,0,-.18,1,0,0)
    label(p,'KORAIL',0,4,139,'#174796',626,870)
    p.save();p.scale(1.28,1);arc(p,-92,0,49,0,Math.PI*2,5,'#e6ebee');p.restore()
  })
  sign('accessBar','#333733',(w,h)=>{
    p.scale(w/972,h/216)
    for(let i=0;i<4;i++){
      p.save();p.translate(40+i*243,9);p.scale(1.94,1.94);person(p,i);p.restore()
    }
    box(p,0,213,972,3,'#454947')
  })
  sign('access','#2a3131',()=>{
    p.save();p.translate(9,21);p.scale(1.45,1.45);person(p,4);p.restore()
    label(p,'교통약자석',255,75,45,white,214)
    label(p,'Priority Seats',255,127,25,white,208)
  })
  const metro=/^K[2-8]$/.test(code)
  sign('maternity',metro?'#ead6d8':'#d6d6d2',(w,h)=>{p.scale(w/372,h/372);maternity(p)})
  sign('maternityFloor',airport?'#c52e5d':'#da337e',(w,h)=>{
    p.scale(w/372,h/372)
    const lines=metro?['핑크카펫,','내일의 주인공을 위한','자리입니다.']:['이 자리는','임산부를 위한','자리입니다.','양보해 주세요!']
    for(const [i,s] of lines.entries())label(p,s,186,87+46*i,metro?33:35,white,335)
  })
  if(five)sign('ad5','#ead6d8',(w,h)=>{p.scale(w/372,h/372);maternity(p)})
  if(airport){
    sign('airportChart',white,(w,h)=>{p.scale(w/640,h/320);airportFacilities(p)})
    airportEnd(p,sign)
  }
  sign('call',white,()=>passengerCall(p))
  sign('staff','#e7e8e6',()=>{
    label(p,'운 전 실',256,84,84,dark,412)
    label(p,'Crew only',256,186,49,dark,430)
  })
  sign('doorLabel',white,(w)=>{
    box(p,0,0,w,73,red)
    label(p,'출입문 주의',212,38,48)
    label(p,'문에 기대지 마세요',212,119,39,dark,396)
    label(p,'Do not lean on doors',212,182,27,dark,395,570)
  })
  sign('caution','#f3d338',()=>{
    for(const [i,s] of [...'손끼임주의'].entries())label(p,s,32,42+i*59,42,dark,54)
  })
  sign('label',white,(w)=>{
    box(p,2,2,w-4,45,'#26364b')
    label(p,'객실 이용 안내',240,23,29)
    for(let i=0;i<4;i++)equipment(p,[0,1,2,3][i],30+i*119,64,64)
    for(const [i,s] of ['소화기','비상통화','임산부석','휠체어석'].entries())label(p,s,62+i*119,153,19,dark,98)
  })
}
