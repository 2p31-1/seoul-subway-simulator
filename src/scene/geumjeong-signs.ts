// Paired signs and platform numbers: https://www.wikitree.co.kr/articles/236625
// Platform 2 updated: https://m.blog.naver.com/qkrtmdwns0x/222721850969
// Royal-blue station boards: https://www.redaily.co.kr/news/articleView.html?idxno=2062
// Door strips: Commons 20201007 4호선 금정역 스크린도어.jpg.
// Keep the photographed three-column guides with present-day destination names.
import {stationFont} from './koreanSigns.ts'

type Ctx=CanvasRenderingContext2D
type Word=[string,string,string]
type Stop=[string,string,string,string]
const navy='#162f64',white='#fffef8',gold='#ffc42c'
const destinations:Word[][]=[
  [['대공원','Seoul Grand Park','大公園'],['사당','Sadang','舍堂'],['불암산','Buramsan','佛巖山']],
  [['구로(인천)','Guro (Incheon)',''],['광운대','Kwangwoon Univ.',''],['청량리(급행)','Cheongnyangni (Exp.)','']],
  [['병점','Byeongjeom','餠店'],['천안','Cheonan','天安'],['신창','Sinchang','新昌']],
  [['산본','Sanbon','山本'],['안산','Ansan','安山'],['오이도','Oido','烏耳島']]
]
const neighbors:Stop[]=[
  ['442','범계','Beomgye',''],['P148','명학','Myeonghak','鳴鶴'],
  ['P150','군포','Gunpo','軍浦'],['444','산본','Sanbon','山本']
]
function label(p:Ctx,t:string,x:number,y:number,h:number,w:number,color=white){
  p.fillStyle=color;p.font='700 '+h+'px '+stationFont(true,t)
  p.textAlign='center';p.textBaseline='middle';p.fillText(t,x,y,w)
}
function platform(p:Ctx,i:number,d:number){
  // The replacement on platform 2 dropped the number box and third line.
  const replacement=i===1
  p.fillStyle=replacement?'#1f4191':navy;p.fillRect(0,0,832,160)
  const n=416+d*237
  p.strokeStyle=white
  if(!replacement){p.lineWidth=3;p.beginPath();p.roundRect(n-52,28,104,104,17);p.stroke()}
  label(p,String(i+1),n,81,86,93)
  const x=416+d*344
  p.lineWidth=15;p.beginPath();p.moveTo(x-48*d,80);p.lineTo(x+47*d,80)
  p.moveTo(x,32);p.lineTo(x+48*d,80);p.lineTo(x,128);p.stroke()
  destinations[i].forEach(([ko,en,han],j)=>{
    const u=416-122*d+(j-1)*191
    label(p,ko,u,replacement?56:39,45,178)
    label(p,en,u,replacement?111:90,23,178)
    if(han)label(p,han,u,128,23,160)
  })
}
// The added boards face travellers looking toward the far screen doors.
// The outer Line 1 track runs left as viewed from the island, Line 4 right.
function station(p:Ctx,i:number,strip:boolean){
  const four=i===0||i===3
  const blue=four?'#168ebc':'#224d96',ink=strip?'#1d2026':white
  p.fillStyle=strip?'#f7f6ef':'#23448d';p.fillRect(0,0,960,strip?160:200)
  const disc=(x:number,y:number,r:number,t:string)=>{
    p.beginPath();p.arc(x,y,r,0,2*Math.PI)
    if(strip){p.fillStyle=blue;p.fill()}
    else{p.lineWidth=2;p.strokeStyle=white;p.stroke()}
    label(p,t,x,y,r*.86,r*1.8)
  }
  disc(353,51,39,four?'443':'P149')
  label(p,'금 정',504,50,71,183,ink)
  label(p,'Geumjeong   衿井',471,111,29,329,ink)
  for(const side of [-1,1]){
    const [id,ko,en,han]=neighbors[(side>0)===four?i:3-i],x=480+side*321
    disc(x+(four?-82:82),60,28,id)
    label(p,ko,x+3,58,43,102,ink);label(p,en,x+3,100,20,199,ink)
    if(han)label(p,han,x+3,127,16,118,ink)
  }
  p.fillStyle=gold;p.beginPath();p.moveTo(four?891:69,48);p.lineTo(four?927:33,74);p.lineTo(four?891:69,100);p.fill()
  p.fillStyle=strip?blue:gold;p.fillRect(0,strip?151:156,960,strip?9:12)
  if(!strip){p.beginPath();p.moveTo(four?948:12,184);p.lineTo(four?970:-10,162);p.lineTo(four?948:12,140);p.fill()}
}
export function geumjeongSigns(make:(id:string,w:number,h:number,draw:(p:Ctx)=>void)=>string){
  return destinations.map((_,i)=>({
    left:make('gj-left-'+i,832,160,p=>platform(p,i,-1)),
    right:make('gj-right-'+i,832,160,p=>platform(p,i,1)),
    name:make('gj-name-'+i,960,200,p=>station(p,i,false)),
    header:make('gj-header-'+i,960,160,p=>station(p,i,true))
  }))
}
