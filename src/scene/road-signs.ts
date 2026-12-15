// Projected station positions from public/data/seoul.json in the same
// east/south metre grid as seoul-streets.bin. Limit the suggested destination
// to stations adjoining this named road. These are scenery, not a survey of
// the individual sign faces or a routing graph.
type Landmark=[name:string,x:number,z:number]
const corridors:Record<string,Landmark[]>={
  한강대로:[['숙대입구',-535,2315],['삼각지',-448,3502],['신용산',-899,4091]],
  노량진로:[['노량진',-3194,5813],['노들',-2159,5886]],
  평화로:[['보산',7003,-38638],['양주',5901,-23101],['녹양',5687,-21465],['회룡',6123,-17526],['망월사',6134,-16017]],
  왕산로:[['신설동',4111,-1109],['제기동',5015,-1364],['청량리',5913,-1564]],
  종로:[['종각',458,-462],['종로3가',1245,-490],['종로5가',2133,-553],['동대문',2922,-641],['동묘앞',3460,-826]],
  아차산로:[['뚝섬',6135,2083],['성수',6904,2379],['건대입구',8063,2839]],
  올림픽로:[['잠실새내',9503,6038],['잠실',10810,5849],['몽촌토성',11905,5382],['천호',12838,3100],['암사',13210,1794]],
  테헤란로:[['강남',4385,7556],['역삼',5207,7236],['선릉',6268,6830],['삼성',7528,6343]],
  강남대로:[['신사',3681,5532],['논현',3844,6092],['신논현',4125,6817],['강남',4385,7556]],
  당산로:[['당산',-6658,3455],['영등포구청',-7199,4516],['문래',-7349,5283]],
  중앙로:[['대화',-20379,-12228],['주엽',-19162,-11559],['정발산',-18099,-10403],['마두',-17701,-9546],['백석',-16799,-8556]],
  통일로:[['연신내',-5049,-5934],['불광',-4205,-4873],['녹번',-3735,-3880],['홍제',-2986,-2519],['독립문',-1781,-947]],
  상계로:[['불암산',8935,-11570],['상계',8435,-10511],['노원',7553,-10029]],
  도봉로:[['쌍문',5001,-9147],['수유',4218,-7989],['미아',4253,-6719],['미아사거리',4606,-5235]],
  공항대로:[['송정',-14675,525],['마곡',-13548,638],['발산',-12421,839],['등촌',-10025,1641],['염창',-9066,2105]],
  천호대로:[['신설동',4189,-948],['용두',5321,-886],['답십리',6602,-91],['장한평',7655,501],['군자',8977,983],['아차산',9883,1588],['광나루',11095,2297]],
  마포대로:[['마포',-2831,2928],['공덕',-2404,2480],['애오개',-1883,1394]],
  화랑로:[['상월곡',6210,-4464],['돌곶이',6937,-4945],['태릉입구',8532,-5688]],
  동일로:[['수락산',6836,-12416],['마들',7039,-11046],['노원',7297,-9812],['중계',7591,-8827],['하계',7976,-7767],['태릉입구',8604,-5835]],
  능동로:[['군자',8976,975],['어린이대공원',8522,2040],['건대입구',8232,2775]],
  송파대로:[['잠실',11096,5738],['송파',11870,7366],['가락시장',12391,8080],['문정',12775,8895],['장지',13089,9667]],
  헌릉로:[['복정',13148,10555],['남위례',14253,11458]],
  산성대로:[['남한산성입구',16074,12700],['신흥',14996,13874],['수진',14381,14269]],
  경원대로:[['선학',-24664,15411],['신연수',-25118,16427],['원인재',-25630,17035],['동막',-26884,18607]]
}

export function roadDestination(road:string,x:number,z:number,yaw:number){
  if(!Object.hasOwn(corridors,road))return ''
  const list=corridors[road]
  const dx=Math.sin(yaw),dz=Math.cos(yaw)
  let best=1650,destination=''
  for(const [name,u,v] of list){
    const ahead=(u-x)*dx+(v-z)*dz
    const offset=Math.abs((u-x)*dz-(v-z)*dx)
    if(ahead<64||ahead>=best||offset>Math.min(143,36+ahead*.15))continue
    best=ahead;destination=name+'역'
  }
  return destination
}

// Blue road-name plate and green destination strip, as at Mugyo-ro.
// https://commons.wikimedia.org/wiki/File:Seoul_CBD_near_Mugyoro_and_Cheonggyecheonro.jpg
// https://www.juso.go.kr/introduction/RoadAddress?section=section_04
export function drawRoadSign(c:CanvasRenderingContext2D,key:string){
  const [type,name,latin,destination]=key.split('|')
  const white='#fcfffa'
  const text=(s:string,x:number,y:number,h:number,w:number)=>{
    c.font='700 '+h+'px Seoul,"Apple SD Gothic Neo","Malgun Gothic","Noto Sans KR",sans-serif'
    c.fillText(s,x,y,w)
  }
  c.clearRect(0,0,256,64)
  c.textAlign='center';c.textBaseline='middle'
  if(type==='speed'){
    c.scale(4,1)
    for(const [r,color] of [[30.5,'#cc211b'],[24.2,white]] as const){
      c.fillStyle=color;c.beginPath();c.arc(32,32,r,0,2*Math.PI);c.fill()
    }
    c.fillStyle='#131922';text(name,32,33,33,43)
    return
  }
  const guide=type==='overhead'&&!!destination
  c.fillStyle='#16429a';c.fillRect(0,0,256,64)
  if(guide){
    c.fillStyle='#006746';c.fillRect(0,0,256,23)
    c.fillStyle=white;c.fillRect(0,22,256,1.6)
    text(destination,135,14,16,177)
  }
  c.strokeStyle=white;c.lineWidth=2
  c.beginPath();c.roundRect(8,3,240,58,5);c.stroke()
  c.fillStyle=white
  if(type==='overhead'){
    c.save();c.translate(30,guide?13:32);c.scale(guide?.55:1,guide?.41:1)
    c.fill(new Path2D('M-4 19V-5L-15 6V-3L0 -19L15 -3V6L4 -5V19Z'))
    c.restore()
  }else{
    c.fill(new Path2D('M12 32L26 11H34L21 32L34 53H26Z M244 32L230 11H222L235 32L222 53H230Z'))
  }
  const x=type==='overhead'&&!guide?144:128
  text(name,x,guide?(latin?36:44):latin?23:33,guide?21:31,185)
  if(latin)text(latin,x,guide?52:48,guide?14:18,184)
}
