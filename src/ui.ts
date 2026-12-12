import {TrainFront,TrainFrontTunnel, TramFront, Map as MapIcon, Activity, Volume2, VolumeOff, Fullscreen, Minimize,
 Settings2, Settings, CircleHelp, Compass, Layers, LocateFixed, Scan, Maximize, Plus, Minus, ChevronDown, ChevronUp, ArrowUpDown,
 ChevronRight, ChevronLeft, Search, X, List, Check, CheckCheck, ArrowRight, ArrowLeft, Radio, RadioTower, Circle,
 Gauge, Armchair, Users, Gamepad2, Pause, Play, FastForward, RotateCcw, RefreshCw, Info, Clock, WifiOff, DoorOpen, DoorClosed,
 Camera, Navigation, PersonStanding, MapPin, Keyboard, CircleAlert, Ellipsis, Eye, EyeOff, Zap, Move, ChevronsUp, ChevronsDown,
 ListFilter, Route, MousePointer2, PanelLeftClose, PanelLeftOpen, Sun, Moon, Sunset, CircleCheck, ExternalLink} from 'lucide'
import {type Line,type Feed,type Vehicle} from './lines.ts'
import {displayCode,displayLine,displayText,operatorSvg} from './identity.ts'

const icons={TrainFront,TrainFrontTunnel,TramFront,MapIcon,Activity,Volume2,VolumeOff,Fullscreen,Minimize,
 Settings2, Settings,CircleHelp,Compass,Layers,LocateFixed,Scan,Maximize,Plus,Minus,ChevronDown,ChevronUp,ArrowUpDown,
 ChevronRight,ChevronLeft,Search,X,List,Check,CheckCheck,ArrowRight,ArrowLeft,Radio,RadioTower,Circle,
 Gauge,Armchair,Users,Gamepad2,Pause,Play,FastForward,RotateCcw,RefreshCw,Info,Clock,WifiOff,DoorOpen,DoorClosed,
 Camera,Navigation,PersonStanding,MapPin,Keyboard,CircleAlert,Ellipsis,Eye,EyeOff,Zap,Move,ChevronsUp,ChevronsDown,
 ListFilter, Route, MousePointer2, PanelLeftClose, PanelLeftOpen, Sun, Moon, Sunset,CircleCheck,ExternalLink}
export type Icon=keyof typeof icons
export const icon=(name:Icon,size=18,width=1.85)=>`<svg aria-hidden="true" class="ico" width="${size}" height="${size}" viewBox="0 0 24 24" stroke="currentColor" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round" fill="none">${icons[name].map(([tag,attrs])=>'<'+tag+' '+Object.entries(attrs).map(([k,v])=>k+'="'+v+'"').join(' ')+'/>').join('')}</svg>`
export const $=<T extends HTMLElement=HTMLElement>(selector:string,root:ParentNode=document):T=>root.querySelector<T>(selector)!
export const all=<T extends HTMLElement=HTMLElement>(selector:string,root:ParentNode=document)=>[...root.querySelectorAll<T>(selector)]
export const action=(name:string,ico:Icon,title:string,size=19,cls='')=>`<button type="button" data-do="${name}" title="${title}" aria-label="${title}" class="ib ${cls}">${icon(ico,size)}</button>`
export const escape=(s:unknown)=>String(s??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;').replaceAll("'",'&#39;')
export function badge(line:Line, code=line.code, cls=''){
  const label = displayCode(code)
  const pair = /^([A-Z]{2})(\d{2})$/.exec(label)
  const content = pair ? `<b>${pair[1]}</b><i>${pair[2]}</i>` : escape(label)
  return `<span class="badge ${cls}" style="--line:${line.color}" aria-label="${escape(label)}">${content}</span>`
}
export const operatorLabel=(code:string)=>`${operatorSvg(code)}${displayLine(code).operator}`
export const identityNotice=`<small>非公式・個人制作</small>`
export const jstatus=(src?:Feed['lines'][string])=>{
  const kind=!src||src.stale?'unknown':src.status
  return `<span class="status ${kind}"><i></i>${src?.stale?'更新停止':kind==='normal'?'平常運転':kind==='disrupted'?'運行情報あり':src?.closed?'運転終了':'未取得'}</span>`
}
export const basis=(t:Vehicle)=>t.basis==='live'?'実位置・補間':t.basis==='timetable'?'時刻表推定':'運行本数から推定'
export const rowText=(t:Vehicle,line:Line)=>`${line.stops[t.from].name}${t.to===null?' 停車中':' → '+line.stops[t.to].name}`
export const dataBadge=(t:Vehicle)=>`<em class="src ${t.basis}">${basis(t)}</em>`
export const volumeIcon=(muted:boolean)=>icon(muted?'VolumeOff':'Volume2',19)
export function clockText(t:string){return t.slice(0,5)+'<small>'+t.slice(5)+'</small>'}
export type Preferences={muted:boolean;volume:number;quality:'auto'|'high'|'low';light:'real'|'day'|'dusk'|'night';assist:boolean;shake:boolean}
export const defaults:Preferences={muted:false,volume:.74,quality:'auto',light:'real',assist:false,shake:true}
export const prefs:Preferences={...defaults}
try{Object.assign(prefs,JSON.parse(localStorage.getItem('ts:prefs:v1')||'{}'))}catch{}
export function savePrefs(){try{localStorage.setItem('ts:prefs:v1',JSON.stringify(prefs))}catch{}}
let timer=0
export function toast(message:string,duration=3100){
  const el=$('#toast')
  el.textContent=displayText(message);el.hidden=false
  window.clearTimeout(timer);timer=window.setTimeout(()=>el.hidden=true,duration)
}
export function showError(e:unknown){
  console.error(e)
  toast(e instanceof Error?e.message:'読み込み中にエラーが発生しました',6500)
}
