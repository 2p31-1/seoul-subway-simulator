import {seoulLabel,stock} from '../seoul/stock.ts'

export type Ctx=CanvasRenderingContext2D
export const white='#f9fbfa',ink='#101d31',yellow='#ffdc37'
export function rect(p:Ctx,x:number,y:number,w:number,h:number,color:string,r=0){
  p.fillStyle=color
  if(!r)p.fillRect(x,y,w,h)
  else{p.beginPath();p.roundRect(x,y,w,h,r);p.fill()}
}
export function label(p:Ctx,s:string,x:number,y:number,size:number,color=white,max=620,weight=700,metro=false){
  const preferred=metro?'"Seoul"':'"Korail"'
  p.font=weight+' '+size+'px '+preferred+',"Apple SD Gothic Neo","Malgun Gothic","Noto Sans KR",sans-serif'
  p.textAlign='center';p.textBaseline='middle';p.fillStyle=color;p.fillText(s,x,y,max)
}
export function metroLabel(p:Ctx,s:string,x:number,y:number,size:number,color=white,max=620,weight=700){
  label(p,s,x,y,size,color,max,weight,true)
}
export function dot(p:Ctx,x:number,y:number,r:number,color:string){
  p.fillStyle=color;p.beginPath();p.arc(x,y,r,0,2*Math.PI);p.fill()
}
export function localTime(seconds:number,twelveHour=false){
  const hour=Math.floor(seconds/3600)%24
  const prefix=twelveHour?(hour<12?'오전 ':'오후 ')+(hour%12||12):String(hour).padStart(2,'0')
  return prefix+':'+String(Math.floor(seconds/60)%60).padStart(2,'0')
}
export function path(p:Ctx,color:string,...xy:number[]){
  p.fillStyle=color;p.beginPath()
  for(let i=0;i<xy.length;i+=2)p.lineTo(xy[i],xy[i+1])
  p.closePath();p.fill()
}

export function transferBadge(p:Ctx,id:string,x:number,y:number,r:number){
  const color=stock[id]?.[2]??'#2577a1'
  dot(p,x,y,r,color)
  dot(p,x,y,r*.81,white)
  label(p,seoulLabel(id).short,x,y+1,r*1.33,color,r*1.38)
}

// Original illustrated posters. The same artwork can fill the printed
// frames or the media portion of a passenger display.
// https://itour.incheon.go.kr/thmtour/rcmdtour/detail.do?cotId=ITA21121017534194965
function portWalk(p:Ctx){
  const dark='#213239',red='#b72925',gold='#ffc95d'
  rect(p,0,0,640,360,'#fff1d2')
  dot(p,511,115,104,'#f8b645')
  for(const x of [355,427,560,632]){
    rect(p,x-8,132,16,225,red)
    rect(p,x-9,296,18,32,gold)
    rect(p,x-16,317,32,43,dark)
  }
  for(const x of [389,494,598]){
    const y=x===494?68:130,w=x===494?83:48
    rect(p,x-w+4,y+38,w*2-8,34,red)
    path(p,dark,x-w-10,y,x-w*.6,y+13,x-w*.43,y-7,x+w*.43,y-7,x+w*.6,y+13,x+w+9,y,x+w-2,y+34,x-w,y+34)
    rect(p,x-w,y+31,w*2,7,gold)
    for(let j=-3;j<=3;j++)dot(p,x+w*j/4,y+57,4,gold)
  }
  for(const x of [445,542]){
    rect(p,x,141,3,111,red)
    dot(p,x,180,21,red);rect(p,x-2,161,5,38,gold)
  }
  rect(p,462,107,64,30,dark,4);label(p,'中 華 街',494,122,16,gold,58)
  label(p,'I N C H E O N    •    C H I N A T O W N',168,50,15,red,263)
  label(p,'인천역 앞',149,129,59,dark,258,800)
  label(p,'차이나타운',171,202,62,red,297,800)
  rect(p,29,247,243,43,dark,20)
  label(p,'1호선  ·  수인분당선',151,269,24,white,202)
}

// https://www.seoul.go.kr/festa/garden/y2026/introduce/location?pc=1
function forestWalk(p:Ctx){
  const dark='#0b4d41'
  rect(p,0,0,640,360,'#f7f3df')
  for(let i=0;i<18;i++){
    const x=310+i*29%374,y=75+i*79%264
    rect(p,x-3,y,6,360-y,dark)
    dot(p,x,y,48+i%3*8,['#f7ce56','#58966d','#b4cb75',dark][i%4])
  }
  for(const x of [330,475,580]){
    path(p,dark,x-28,208,x+6,229,x+33,201,x+5,237)
    rect(p,x,216,6,145,dark)
  }
  rect(p,24,31,95,34,dark,16)
  label(p,'숲 산책',71,49,18,white,76)
  label(p,'서울숲',139,147,82,dark,228,800)
  label(p,'S E O U L   F O R E S T',135,209,19,dark,218)
  label(p,'수인분당선 서울숲역',135,280,25,dark,225)
}

// Ttukseom access: https://hangang.seoul.go.kr/www/contents/656.do?mid=452
// Seokchon Lake: https://korean.visitseoul.net/jamsil/석촌호수-야경/KOP016328
function waterside(p:Ctx,lake:boolean){
  const navy='#0d3753',aqua='#059caa'
  rect(p,0,0,640,360,lake?'#f9dfdc':'#c4edee')
  rect(p,0,248,640,112,aqua)
  dot(p,509,112,85,lake?'#f39282':'#ffd372')
  if(lake){
    path(p,navy,435,233,452,99,466,16,484,13,498,118,505,234)
    path(p,'#6092a7',464,235,473,14,484,13,493,125,496,235)
    for(let j=0;j<13;j++)rect(p,459-j*1.5,43+j*15,28+j*2.5,1,'#eaf0e8')
    for(let i=0;i<29;i++)dot(p,i*25,243,9+i*7%18,i%4?navy:'#297f79')
    label(p,'석촌호수',185,111,78,navy,310,850)
    label(p,'S E O K C H O N    L A K E',172,47,18,navy,286)
    label(p,'2·8호선  잠실역 2번 출구',178,187,26,navy,293)
  }else{
    rect(p,332,166,308,17,navy)
    for(let i=0;i<5;i++){
      const x=361+68*i
      rect(p,x,183,13,74,navy)
      rect(p,x-5,181,23,15,navy)
    }
    rect(p,343,131,288,27,white,9)
    for(let i=0;i<16;i++)rect(p,351+17*i,136,12,12,navy)
    rect(p,343,152,288,4,'#828c35')
    path(p,'#7ab460',0,273,175,231,390,188,438,249,222,281,0,300)
    label(p,'뚝섬한강공원',183,109,56,navy,309,850)
    label(p,'T T U K S E O M    •    H A N G A N G',184,49,14,navy,301)
    label(p,'7호선  자양역 3번 출구',155,171,25,navy,252)
  }
  for(let i=0;i<42;i++)rect(p,i*119%648,264+(i*53%94),7+i%27,2,i%3?'#55c6cc':'#f9c9ba')
}

export function campaign(p:Ctx,variant:number,w=640,h=360){
  p.save();p.scale(w/640,h/360)
  p.beginPath();p.rect(0,0,640,360);p.clip()
  switch(variant%8){
    case 4:portWalk(p);break
    case 5:forestWalk(p);break
    case 6:waterside(p,false);break
    case 7:waterside(p,true);break
    case 0:{
      const sky=p.createLinearGradient(0,0,0,285)
      sky.addColorStop(0,'#628dda');sky.addColorStop(.55,'#f3a9a0');sky.addColorStop(1,'#ffdda2')
      p.fillStyle=sky;p.fillRect(0,0,640,360)
      dot(p,482,160,83,'#fff4bc')
      path(p,'#97678c',152,247,330,186,412,197,540,123,610,144,640,118,640,256)
      for(let i=0;i<43;i++)rect(p,i*16,235-(i*137%49),15,73,'#5b5883')
      rect(p,523,50,5,105,'#414574');rect(p,517,78,17,21,'#414574');rect(p,516,75,19,5,white)
      rect(p,0,239,640,121,'#4266a1')
      for(let i=0;i<58;i++)rect(p,i*149%640,242+i*59%118,13+i%48,3,i%4?'#919abb':'#ffcb92')
      for(let i=-1;i<6;i++){
        const x=i*132
        rect(p,x,252,14,52,'#242c51')
        for(let j=0;j<8;j++){
          const a=Math.sin(j*Math.PI/8)*42,b=Math.sin((j+1)*Math.PI/8)*42
          path(p,'#432f61',x+j*17,255-a,x+(j+1)*17,255-b,x+(j+1)*17,262-b,x+j*17,262-a)
          rect(p,x+j*17,255-a,3,a,'#432f61')
        }
      }
      rect(p,0,253,640,10,'#222447')
      label(p,'노을 따라 한강 산책',235,112,53,'#322755',420,800)
      label(p,'이촌한강공원  ·  이촌역 4번 출구',223,168,25,'#3c3055',403)
      label(p,'S E O U L    R I V E R S I D E',176,47,18,white)
      break
    }
    case 1:{
      rect(p,0,0,640,360,'#fcedc5')
      for(let i=0;i<3;i++){
        const x=390+i*93
        rect(p,x,50,84,240,['#da4638','#234591','#028372'][i])
        for(let j=0;j<4;j++)dot(p,x+42,83+56*j,28,['#fee084','#ff9980','#9ae2bd'][i])
      }
      rect(p,30,45,100,35,'#dd4b33',17)
      label(p,'기획 전시',80,64,19)
      label(p,'도시의',151,141,72,ink,270,850)
      label(p,'색과 리듬',202,219,76,ink,345,850)
      label(p,'서울의 일상을 담은 그래픽 포스터전',201,287,21,ink,350)
      label(p,'C O L O R   &   R H Y T H M',509,318,16,ink)
      break
    }
    case 2:{
      rect(p,0,0,640,360,'#def3eb')
      dot(p,540,170,205,'#7fd5cc')
      for(let i=0;i<4;i++){
        const x=405+71*i,y=190+i%2*41
        rect(p,x-5,y,10,100,'#375248')
        dot(p,x,y-51,62,i%2?'#299477':'#128267');dot(p,x-16,y-91,34,'#6abb81')
      }
      path(p,'#82bd66',0,308,499,260,640,282,640,360,0,360)
      path(p,'#ffefd3',308,360,561,276,502,324,486,360)
      label(p,'주말엔 전철 여행',152,70,27,'#09776c')
      label(p,'서울숲에서',207,146,68,'#103f38',365,850)
      label(p,'잠시, 쉼',163,218,68,'#103f38')
      label(p,'수인분당선  서울숲역  3번 출구',205,271,24,'#185648',355)
      break
    }
    default:{
      rect(p,0,0,640,360,'#094985')
      rect(p,35,44,139,41,'#c2ebff',24)
      label(p,'지하철 에티켓',104,66,20,'#0a4975')
      label(p,'내리는 분이',207,149,62,white,353)
      label(p,'먼저예요!',187,222,69,yellow,318)
      label(p,'출입문 양쪽에서 기다려 주세요',205,301,25)
      rect(p,413,50,175,259,white,28)
      rect(p,432,71,137,244,'#9cdaf7',9)
      rect(p,491,181,20,113,'#144879')
      path(p,'#144879',454,246,548,246,501,302)
      dot(p,501,126,24,'#144879')
      rect(p,468,157,66,67,'#144879',22)
    }
  }
  p.restore()
}
