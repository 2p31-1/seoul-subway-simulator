// Dimensions and liveries are representative game models. Colour of the
// destination badge is independent of the paint on the train.
export const stock:Record<string,[series:string,cars:number,color:string,body:number,band:number,accent:number,seats:number]> = {
  K1:['312000',10,'#1654ab',0xe7e6e2,0x074ca8,0xd73f42,0x305587],
  K2:['2000',10,'#00a85a',0xe5e9eb,0x009754,0x84ce42,0x202e5e],
  K3:['3000',10,'#ee7b16',0xc5cdd0,0xed6c24,0x854231,0xc65742],
  K4:['4000',10,'#00a4d8',0xf4f5f4,0x168fcb,0x60d5ef,0x295695],
  K5:['5000',8,'#9365c4',0xe4e9ec,0x774293,0xb696db,0x645188],
  K6:['6000',8,'#b86628',0xc7cdd2,0xab592a,0xf3ad42,0x994c46],
  K7:['7000',8,'#788424',0xd2d9dd,0x697421,0xaec248,0x37797a],
  K8:['8000',6,'#ec4278',0xd4dadd,0xd73369,0xf695b5,0x924771],
  K9:['9000',6,'#ba9e63',0xc6cdd1,0xb19862,0x373840,0x815854],
  Ka:['1000',8,'#769ed0',0xe9eff4,0x769ed0,0x304362,0x35789e],
  Kb:['2000',2,'#f6a947',0xe9eff4,0xf6a947,0x304362,0x35789e],
  Kc:['321000',8,'#76bdae',0xc6cdd3,0x183880,0xec4536,0x35789e],
  Kd:['351000',6,'#e6b112',0xc6cdd3,0xe6b112,0xec4536,0x35789e],
  Ke:['2000',6,'#2494ca',0xe9eff4,0x2494ca,0x304362,0x35789e],
  Kf:['361000',8,'#168979',0xc6cdd3,0x3267bd,0x47cde0,0x35789e],
  Kg:['D000',6,'#d42a3e',0xe9eff4,0xd42a3e,0x304362,0x35789e],
  Kh:['371000',4,'#3174ca',0xc6cdd3,0x2c6ab2,0xd5e4e4,0x35789e],
  Ki:['391000',4,'#84b641',0xc6cdd3,0x7dbb43,0x394f5c,0x35789e],
  Kj:['U100',2,'#f29432',0xe9eff4,0xf29432,0x304362,0x35789e],
  Kk:['Y100',1,'#64b750',0xe9eff4,0x72b94c,0x294064,0x35789e],
  Kl:['UL000',2,'#abc844',0xe9eff4,0xabc844,0x304362,0x35789e],
  Km:['1000',2,'#bb9145',0xe9eff4,0xbb9145,0x304362,0x35789e],
  Kn:['SL000',3,'#617eaa',0xe9eff4,0x617eaa,0x304362,0x35789e],
  Ko:['A000',8,'#99589d',0xcbd4de,0x165fb5,0x81d3f0,0x35789e],
  Kp:['UTM',2,'#e9aa21',0xf9b729,0xe79b1a,0x343546,0x594e80]
}
const regional:Record<string,string[]>={
  a:['인천1호선','Incheon 1','인천교통공사'],
  b:['인천2호선','Incheon 2','인천교통공사'],
  c:['경의중앙선','Gyeongui–Jungang','한국철도공사'],
  d:['수인분당선','Suin–Bundang','한국철도공사'],
  e:['공항철도','Airport Railroad','공항철도'],
  f:['경춘선','Gyeongchun','한국철도공사'],
  g:['신분당선','Shinbundang','네오트랜스'],
  h:['경강선','Gyeonggang','한국철도공사'],
  i:['서해선','Seohae','한국철도공사'],
  j:['의정부경전철','U Line','의정부경량전철'],
  k:['용인경전철','EverLine','용인경량전철'],
  l:['우이신설선','Ui–Sinseol','우이신설선'],
  m:['김포골드라인','Gimpo Goldline','김포골드라인'],
  n:['신림선','Sillim','남서울경전철'],
  p:['공항 자기부상','Airport Maglev','인천국제공항'],
  o:['GTX-A','GTX-A','지티엑스에이운영'],
}
export function seoulLabel(code:string) {
  const n=code[1]
  if(regional[n]){
    const [name,en,operator]=regional[n]
    return {name,en,operator,operatorEn:en,short:en==='GTX-A'?'A':name.startsWith('인천')?'인'+name[2]:name.slice(0,2)}
  }
  const operator=n==='1'?'수도권 전철':n==='9'?'서울시메트로9호선':'서울교통공사'
  const operatorEn=n==='1'?'Metropolitan Rail':n==='9'?'Metro 9':'Seoul Metro'
  return {name:n+'호선',en:'Line '+n,short:n,operator,operatorEn}
}
