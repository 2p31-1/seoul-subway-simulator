// Drives to compare step by step. Each is a pose of poses.json with, besides,
// fps (steps per second), seconds, every (steps between two pictures), acts
// before a step at a time in seconds, flight keys to hold, and shake. 'ride' hands the train to
// the automatic driver, which both editions compute alike.
// With app the whole game runs, with its panels and menus, and the acts are
// keys: press strikes one, down and up hold it.
const ride=[{at:0,do:'ride'}]
// iPhone 17 Pro: points, pixels in a point, and the parts of the screen kept
// free at the top, right, bottom and left.
const upright={size:[402,874],scale:3,insets:[62,0,34,0]},sideways={size:[874,402],scale:3,insets:[0,62,20,62]}
export const drives=[
  {id:'oksu-cab',note:'옥수 운전실에서 문 닫힘, 출발, 동호대교, 압구정 정차와 문 열림',
    route:'K3',station:'옥수',doors:true,acts:ride,seconds:165,every:6},
  {id:'geumho-tunnel',note:'옥수에서 금호 쪽 터널 진입, 운전실',
    route:'K3',dir:-1,station:'옥수',offset:40,speed:30,acts:ride,seconds:45,every:3},
  {id:'oksu-portal',note:'금호 쪽 터널에서 옥수로 진출, 운전실',
    route:'K3',station:'옥수',offset:-560,speed:55,acts:ride,seconds:45,every:3},
  {id:'seoul-portal',note:'1호선 서울역에서 남영 쪽 갱구로 진출, 운전실',
    route:'K1',station:'서울역',offset:60,speed:40,acts:ride,seconds:45,every:1},
  {id:'cheongnyangni-portal',note:'1호선 청량리에서 회기 쪽 갱구로 진출, 운전실',
    route:'K1',dir:-1,station:'청량리',offset:20,speed:40,acts:ride,seconds:45,every:3},
  {id:'namyeong-tunnel',note:'1호선 남영에서 서울역 쪽 갱구로 진입, 앞 시점',
    route:'K1',dir:-1,station:'남영',offset:1050,speed:55,view:'front',acts:ride,seconds:35,every:3},
  {id:'hoegi-tunnel',note:'1호선 회기에서 청량리 쪽 갱구로 진입, 앞 시점',
    route:'K1',station:'회기',offset:650,speed:55,view:'front',acts:ride,seconds:35,every:3},
  {id:'hangang-exterior',note:'한강철교를 건너는 열차, 외부 시점',
    route:'K1',station:'용산',offset:700,speed:60,view:'exterior',acts:ride,seconds:60,every:3},
  {id:'hangang-drone',note:'한강철교를 건너는 열차, 드론 시점',
    route:'K1',station:'용산',offset:900,speed:65,view:'drone',acts:ride,seconds:40,every:3},
  {id:'platform-arrival',note:'지하 승강장에서 본 진입, 정차, 승강장 문과 승객',
    route:'K2',station:'강남',offset:-260,speed:50,view:'free',spot:[240,-4.2,2.6],yaw:150,acts:ride,seconds:60,every:3},
  {id:'saloon-doors',note:'객실에서 본 정차와 문 동작',
    route:'K3',station:'압구정',offset:-160,speed:40,view:'passenger',acts:ride,seconds:50,every:3},
  {id:'cheongdam-rain-night',note:'비 오는 밤 청담대교에서 청담 쪽 터널 진입, 앞 시점',
    route:'K7',station:'자양',offset:420,speed:60,view:'front',time:'22:00',weather:'rain',acts:ride,seconds:60,every:3},
  {id:'front-shake',note:'흔들림을 켠 지상 주행, 앞 시점',shake:true,
    route:'K3',station:'옥수',offset:300,speed:75,view:'front',acts:ride,seconds:15,every:3},
  {id:'changeover',note:'남태령 교직·교류 전환 구간, 운전실',
    route:'K4',station:'남태령',offset:200,speed:50,acts:ride,seconds:50,every:6},
  {id:'dusk-falls',note:'낮에서 해 질 녘으로 바뀌는 순간, 뚝섬 고가 앞 시점',
    route:'K2',station:'뚝섬',offset:100,speed:40,view:'front',time:'16:20',acts:ride,seconds:65,every:6},
  {id:'night-falls',note:'해 질 녘에서 밤으로 바뀌는 순간, 성수 드론 시점',
    route:'K2',station:'성수',offset:-300,speed:40,view:'drone',time:'17:33',acts:ride,seconds:65,every:6},
  {id:'snow-fields',note:'눈 오는 연천 들판, 앞 시점',
    route:'K1',station:'연천',offset:2000,speed:90,view:'front',weather:'snow',acts:ride,seconds:40,every:6},
  {id:'crossing',note:'백빈 건널목 차단기와 길, 앞 시점',
    route:'Kc',station:'용산',offset:150,speed:45,view:'front',acts:ride,seconds:50,every:6},
  {id:'gaehwa-depot',note:'개화 출발과 차량기지, 앞 시점',
    route:'K9',station:'개화',doors:true,view:'front',acts:ride,seconds:70,every:6},
  {id:'terminus',note:'인천 종착, 승강장에서 본 정차와 전원 하차',
    route:'K1',station:'인천',offset:-120,speed:30,view:'free',spot:[100,4.4,2.75],yaw:180,time:'08:00',acts:ride,seconds:80,every:6},
  {id:'buffer-crash',note:'완충기 충돌, 외부 시점',
    route:'K1',station:'인천',offset:-60,speed:60,notch:5,view:'exterior',seconds:10,every:1},
  {id:'overspeed',note:'곡선 과속 탈선, 외부 시점',
    route:'K4',dir:-1,station:'산본',offset:1205,speed:90,notch:5,view:'exterior',seconds:10,every:1},
  {id:'glide-yeouido',note:'여의도 상공 활공',
    route:'K1',station:'용산',offset:1400,speed:60,view:'glide',hold:['right'],acts:ride,seconds:40,every:3},
  {id:'free-flight',note:'성수 거리 위를 앞으로 나는 자유 시점',
    route:'K2',station:'성수',offset:-250,speed:40,view:'free',spot:[0,30,22],hold:['forward','fast'],acts:ride,seconds:30,every:3},
  {id:'window-river',note:'창가 자리에서 본 한강철교',
    route:'K1',station:'용산',offset:1000,speed:70,view:'window',acts:ride,seconds:40,every:6},
  {id:'app-ato',app:true,note:'조작판 포함, 성수에서 ATO로 문 닫힘부터 다음 역 정차와 문 열림까지',
    route:'K2',station:'성수',doors:true,acts:[{at:1,press:'Space'},{at:8,press:'KeyF'}],seconds:125,every:8},
  {id:'app-manual',app:true,note:'조작판 포함, 손으로 가속·타행·제동, 전조등, 배속, 일시정지, 조작판 숨김',
    route:'K3',station:'옥수',doors:true,acts:[{at:1,press:'Space'},{at:8,down:'KeyW'},{at:10,up:'KeyW'},{at:18,press:'KeyU'},{at:20,press:'KeyU'},
      {at:22,press:'KeyN'},{at:25,press:'KeyT'},{at:30,press:'KeyT'},{at:32,press:'KeyT'},{at:34,press:'KeyP'},{at:36,press:'KeyP'},
      {at:38,press:'KeyH'},{at:40,press:'KeyH'},{at:42,down:'KeyS'},{at:44,up:'KeyS'},{at:50,press:'KeyL'},{at:52,press:'KeyP'},{at:54,press:'KeyB'}],seconds:65,every:8},
  {id:'app-ride',app:true,note:'조작판 포함, 승객 모드로 옥수에서 압구정, 시점 바꾸기',
    route:'K3',station:'옥수',doors:true,acts:[{at:1,press:'KeyC'},{at:20,press:'Digit4'},{at:30,press:'Digit5'},{at:40,press:'Digit6'},{at:50,press:'Digit2'},
      {at:60,press:'KeyC'}],seconds:70,every:8},
  {id:'app-flight',app:true,note:'조작판 포함, 밤의 드론, 자유 비행, 활공',
    route:'K2',station:'성수',offset:-300,speed:40,notch:2,time:'22:00',acts:[{at:1,press:'Digit8'},{at:6,press:'Digit9'},{at:8,down:'KeyW'},{at:12,up:'KeyW'},
      {at:14,press:'Digit0'},{at:16,down:'KeyD'},{at:19,up:'KeyD'},{at:22,press:'Digit2'},{at:24,press:'KeyF'}],seconds:30,every:8},
  {id:'app-changeover',app:true,note:'조작판 포함, 남태령 절연구간 안내와 절환 단추',
    route:'K4',station:'남태령',offset:200,speed:50,acts:[{at:1,down:'KeyW'},{at:3,up:'KeyW'},{at:14,press:'KeyN'},
      ...[18,21,24,27,30].flatMap(at=>[{at,press:'KeyJ'},{at:at+1,press:'KeyK'}])],seconds:50,every:8},
  {id:'app-buttons',app:true,note:'조작판 포함, 단추와 안내의 색이 바뀌는 0.16초를 걸음마다',
    route:'K2',station:'성수',doors:true,acts:[{at:.5,press:'Space'},{at:6,press:'KeyU'},{at:6.5,press:'Digit8'},{at:7,press:'Digit2'},{at:7.5,press:'KeyF'}],seconds:8.5,every:1},
  {id:'app-terminus',app:true,note:'조작판 포함, 인천 종착과 결과 화면',
    route:'K1',station:'인천',offset:-120,speed:30,time:'08:00',acts:[{at:30,press:'Space'}],seconds:60,every:8},
  {id:'app-crash',app:true,note:'조작판 포함, 완충기 충돌과 뒤의 화면',
    route:'K1',station:'인천',offset:-60,speed:60,notch:5,seconds:12,every:4},
  {id:'app-small',app:true,note:'조작판 포함, 마우스를 쓰는 작은 창의 좁은 조작판, 손 운전과 시점, 일시정지',
    route:'K3',station:'옥수',doors:true,size:[820,500],acts:[{at:1,press:'Space'},{at:8,down:'KeyW'},{at:10,up:'KeyW'},{at:14,press:'Digit4'},{at:17,press:'Digit1'},
      {at:20,press:'KeyP'},{at:21,press:'KeyP'},{at:22,press:'KeyF'},{at:26,press:'KeyC'}],seconds:30,every:8},
  // Fingers on a phone: tap strikes an element, grab, pull (from where it was
  // grabbed) and lift hold it. part is the place within it, 0 at the top.
  {id:'phone-ato',app:true,...upright,note:'휴대폰 세로, 성수에서 문 닫기와 ATO 출발부터 다음 역의 문 열림까지',
    route:'K2',station:'성수',doors:true,acts:[{at:0,tap:'#view',part:.3},{at:1,tap:'#door'},{at:8,tap:'#ato'},{at:20,tap:'#view',part:.3},{at:30,tap:'[data-sheet=menu]'}],seconds:120,every:16},
  {id:'phone-lever',app:true,...sideways,note:'휴대폰 가로, 레버로 가속·타행·제동, 서랍과 시점',
    route:'K3',station:'옥수',offset:120,speed:20,acts:[{at:0,tap:'#view',part:.3},{at:1,grab:'#driver .knob'},{at:1.25,pull:[0,-26]},{at:1.5,pull:[0,-66]},{at:2,lift:true},
      {at:8,tap:'#driver [data-act=brake]'},{at:9,tap:'#driver [data-act=neutral]'},{at:11,tap:'#driver [data-act=power]'},
      {at:15,tap:'[data-sheet=views]'},{at:16,tap:'[data-view=front]'},{at:20,tap:'[data-sheet=cab]'},{at:21,tap:'#sheet-cab [data-act=headlight]'},{at:24,tap:'#view',part:.3},
      {at:26,tap:'#driver [data-act=emergency]'},{at:29,tap:'#driver [data-act=neutral]'},{at:30,grab:'#driver .knob'},{at:30.5,pull:[0,60]},{at:31,pull:[0,104]},{at:33,lift:true}],seconds:42,every:8},
  {id:'phone-hold',app:true,...sideways,note:'휴대폰 가로, 역행을 길게 누르고 레버를 끝까지 당겨 비상제동',
    route:'K3',station:'옥수',offset:120,speed:20,acts:[{at:0,tap:'#view',part:.3},{at:1,grab:'#driver [data-act=power]'},{at:3,lift:true},
      {at:6,grab:'#driver .knob'},{at:6.5,pull:[0,120]},{at:7,pull:[0,240]},{at:9,lift:true}],seconds:14,every:4},
  {id:'phone-flight',app:true,...upright,note:'휴대폰 세로, 밤의 드론과 활공, 카메라 단추',
    route:'K2',station:'성수',offset:-300,speed:40,notch:2,time:'22:00',acts:[{at:0,tap:'#view',part:.3},{at:1,tap:'[data-sheet=views]'},{at:2,tap:'[data-view=drone]'},
      {at:8,grab:'#flight [data-flight=right]'},{at:11,lift:true},{at:13,tap:'[data-sheet=views]'},{at:14,tap:'[data-view=glide]'},{at:17,grab:'#flight [data-flight=left]'},{at:19,lift:true}],seconds:24,every:8}
]
const base={dir:1,offset:0,view:'cab',yaw:0,pitch:0,time:'12:00',date:'2026-03-20',weather:'clear',speed:0,notch:0,
  doors:false,hud:false,headlight:true,foglight:false,size:[1440,810],elapsed:3,tags:[],shake:false,hold:[],fps:30}
/** Complete drives in the form of selectPoses(), with acts by step. */
export const loadDrives=()=>drives.map(d=>{
  const o={...base,...d,hud:!!d.app}
  // Of steps of 1/32 s every sum is exact. The clocks of the two editions
  // begin at different times, and lamps that blink would else differ.
  if(d.app)o.fps=32
  return {...o,steps:Math.round(o.seconds*o.fps),acts:(o.acts??[]).map(({at,...a})=>({...a,step:Math.round(at*o.fps)+1}))}
})
