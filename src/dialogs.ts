import {lines,branches,isToei,mainCode,routeName,jp,jst,terminal,type Network,type Journey,type Vehicle,type Feed,type Dir} from './lines.ts'
import {icon,$,action,badge,escape,dataBadge,rowText,jstatus,prefs,operatorLabel,type Preferences} from './ui.ts'
import {displayLine,displayCode,displayText} from './identity.ts'

const d=$<HTMLDialogElement>
export function modal(title:string,body:string,kind='',focus=true){
  const el=d('#modal')
  $('#dialog-title').textContent=title
  $('#dialog-content').innerHTML=body
  $('#dialog-content').scrollTop=0
  el.dataset.kind=kind
  if(!el.open)el.showModal()
  if(focus) $('button',el)?.focus({preventScroll:true})
}
export function lineList(net:Network,codes=branches,sel='',extra=false){
  const block=(display:string[])=>display.map(code=>{
    const l=net[code]
    return `<button class="list-row" data-line="${code}">${badge(l,l.code)}
    <span class="value"><strong>${routeName(l)}</strong><small>${extra?displayLine(code).en:l.stops[0].name+' − '+l.stops.at(-1)!.name}</small></span>
    <span class="sub">${l.model}</span>${code===sel?icon('Check',18):icon('ChevronRight',15)}</button>`
  }).join('')
  const head=codes.filter(c=>!isToei(c)),tail=codes.filter(c=>isToei(c))
  return `${head.length?operatorHeading('G')+block(head.sort((a,b)=>branches.indexOf(mainCode(a))-branches.indexOf(mainCode(b)))):''}
  ${tail.length?operatorHeading('A')+block(tail):''}`
}
function operatorHeading(code:string){
  return `<h3 class="operator-heading">${operatorLabel(code)}<small>${displayLine(code).operatorEn}</small></h3>`
}
export function stationRows(net:Network,code:string,indices:number[],current=-1){
  const l=net[code]
  return indices.map(i=>{
    const st=l.stops[i]
    const links=lines.filter(k=>k!==mainCode(code)&&net[k].stops.some(s=>s.name===st.name))
    return `<button class="list-row station ${i===current?'here':''}" data-stop="${code},${i}">
    ${badge(l,st.code,'num')}<span class="value"><strong>${st.name}${code==='E'&&st.code==='E28'?'<em>'+(i===0?'新宿西口側':'光が丘側')+'</em>':''}</strong><small>${st.en}</small></span>
    <span class="transfers">${links.map(id=>badge(net[id],id,'mini')).join('')}</span>
    ${i===current?icon('Check',18):icon('ChevronRight',15)}</button>`
  }).join('')
}
export function search(net:Network,active:Journey){
  modal('駅・路線を検索',`<div class="searchbox">${icon('Search',19)}<input id="query" type="search" autocomplete="off" placeholder="例　銀座、${displayCode('G09')}、Shibuya" aria-label="駅・路線の検索"></div><div id="matches"></div>`,'search',false)
  const field=$<HTMLInputElement>('#query')
  const list=$('#matches')
  function results(){
    const q=jp(field.value)
    if(!q){
      list.innerHTML=`<h3>主な駅</h3>${[['G',8],['M',16],['G',0],['M',7],['G',15],['G',18],['M',24],['E',23],['Z',13]].map(([code,i])=>stationRows(net,String(code),[+i])).join('')}<h3>路線</h3>${lineList(net,branches,active.line.code,true)}`
      return
    }
    const matching=branches.filter(code=>{
      const line=net[code], label=displayLine(code)
      return [line.operator, line.name, line.en, line.model, label.operator, label.operatorEn, routeName(line), label.en]
        .some(value=>jp(value).includes(q)) || jp(code)===q || jp(label.short)===q
    })
    const stations=Object.values(net).map(line=>stationRows(net,line.code,line.stops.flatMap((st,i)=>
      jp(st.name+'駅').includes(q)||jp(st.en).includes(q)||jp(st.code).includes(q)||jp(displayCode(st.code)).includes(q)?[i]:[]))).join('')
    const exact = matching.filter(code=>{
      const label=displayLine(code)
      return [code,label.short,label.name,label.en].some(v=>jp(v)===q)
    })
    const other = matching.filter(code=>!exact.includes(code))
    list.innerHTML=lineList(net,exact,active.line.code,true)+(stations?'<h3>駅</h3>'+stations:'')+
      lineList(net,other,active.line.code,true)||'<p class="empty">一致する駅や路線がありません</p>'
  }
  field.oninput=results
  field.onkeydown=e=>{
    if(e.key==='Enter'&&!e.isComposing){
      e.preventDefault()
      $('button',list)?.click()
    }
  }
  results();field.focus()
}
export function stationDialog(net:Network,plan:Journey){
  const line=plan.line
  const switcher=line.code==='M'||line.code==='Mb'?`<div class="pills"><button data-branch="M" aria-pressed="${line.code==='M'}">荻窪 − 池袋</button><button data-branch="Mb" aria-pressed="${line.code==='Mb'}">方南町支線</button></div>`:''
  modal(routeName(line)+' の出発駅',switcher+stationRows(net,line.code,line.stops.map((_,i)=>i),plan.start),'stations')
  $('.here')?.scrollIntoView({block:'center',behavior:'instant'})
}
export function directions(plan:Journey){
  const {line,start}=plan
  const list=([1,-1] as Dir[]).map(dir=>{
    const target=terminal(line,dir)
    if(target===start)return ''
    const name=line.stops[target].name
    const next=line.stops[start+dir]
    return `<button class="list-row" data-dir="${dir}">${badge(line,line.stops[target].code,'num')}
     <span class="value"><strong>${name}方面</strong><small>次は ${next.name}　·　${Math.abs(line.stops[start].d-line.stops[target].d)/1000} km</small></span>
     ${plan.dir===dir?icon('Check',20):icon('ChevronRight',16)}</button>`
  }).join('')
  modal('行き先を選択',`<h3>${line.stops[start].name} 発</h3>${list}
  <button class="link-row" data-do="stations">${icon('MapPin',16)}出発駅を変更</button>`,'directions')
}
export function serviceDialog(net:Network,feed?:Feed){
  const part=(codes:string[])=>codes.map(c=>{
    const line=net[c],status=feed?.lines[c]
    const count=feed?.trains.filter(t=>t.line===c).length
    const source=status?.updatedAt?'　'+jst(status.updatedAt)+(status.source==='metro'?' 確認':' 更新'):''
    return `<button class="list-row service" data-service="${c}">${badge(line)}<span class="value"><strong>${routeName(line)}</strong>
    <small>${escape(displayText(status?.text||'情報未取得'))}${escape(source)}</small></span>
    <span class="aside">${jstatus(status)}<small>${count?'位置情報 '+count+' 本':status?.closed?'運転終了':'列車位置の配信なし'}</small></span>${icon('ChevronRight',14)}</button>`
  }).join('')
  modal('運行状況',`<div class="caption">${icon('Radio',16)}<span>${feed?'最終照会　'+jst(feed.now)+' JST':'接続を確認しています'}</span><button data-do="refresh" title="再取得">${icon('RefreshCw',16)}</button></div>
    ${operatorHeading('G')}${part(lines.filter(k=>!isToei(k)))}${operatorHeading('A')}${part(lines.filter(isToei))}
    <p class="note">事業者名と路線名は架空です。運行状況と列車位置は別の情報です。遅れや運休の範囲は公式発表をご確認ください。</p>
    <button class="link-row" data-do="credits">${icon('Info',17)}配信元・推定方法</button>`,'status')
}
export function trainRows(net:Network,ts:Vehicle[],selected?:Vehicle){
  return ts.map(t=>{
    const line=net[t.line]
    if(!line?.stops[t.from])return ''
    const end=t.from===t.destinationIndex
    const late=t.delay&&t.delay>=60?`<em class="late">+${Math.round(t.delay/60)}分</em>`:''
    return `<button data-vehicle="${escape(t.id)}" class="list-row train-row ${selected?.id===t.id?'here':''}">${badge(line,t.line)}
      <span class="value"><strong>${escape(t.destination)}行 <em>${escape(displayText(t.type))}</em></strong><small>${rowText(t,line)} ${end?'・終着':''}${late}</small></span>
      <span class="aside"><small>${escape(t.number)}</small>${dataBadge(t)}</span>${icon('ChevronRight',15)}</button>`
  }).join('')
}
export function trainDialog(net:Network,plan:Journey,ts:Vehicle[],filter?:string){
  const code=filter??plan.line.code
  const list=ts.filter(t=>code==='live'?t.basis==='live':t.line===code)
  const source=list[0]?.basis
  const hasActual=list.some(t=>t.basis==='live')
  const mixed=hasActual&&list.some(t=>t.basis!=='live')
  const text=!list.length?'現在、選択できる列車はありません。出発駅を指定して乗車・運転できます。':
    hasActual?'駅・駅間の情報をもとに現在位置を補間しています。'+(mixed?displayLine('I').name+'の一部に時刻表推定を含みます。':''):
    source==='timetable'?'公開時刻表の停車時刻から推定した列車です。':'運行本数と駅間の平均所要時間から推定した列車です。実際の列車番号・位置とは異なります。'
  modal('列車を選択',`<div class="select-line"><select id="train-filter" aria-label="列車を路線で絞り込み">
    <option value="live">${displayLine('A').operator} 4 路線　実データのみ</option>${branches.map(k=>`<option value="${k}" ${code===k?'selected':''}>${displayCode(k)}　${routeName(net[k])}</option>`).join('')}
    </select>${icon('ChevronDown',15)}<span>${list.length} 本</span></div>
    <p class="note">${text}</p>
    ${trainRows(net,list.sort((a,b)=>a.from-b.from||b.dir-a.dir),plan.train)}`,'trains')
  $<HTMLSelectElement>('#train-filter').onchange=e=>trainDialog(net,plan,ts,(e.target as HTMLSelectElement).value)
}
export function settings(){
  const pills=(key:keyof Preferences,opts:[string,string][])=>`<div class="pills">${opts.map(([v,k])=>`<button data-pref="${key}" data-val="${v}" aria-pressed="${String(prefs[key])===v}">${k}</button>`).join('')}</div>`
  modal('設定',`
    <h3>音量</h3><div class="slider">${action('sound','Volume2','サウンド',20,'sound')}<input type="range" aria-label="音量" data-range="volume" min="0" max="100" value="${Math.round(prefs.volume*100)}"><span id="vol-val">${Math.round(prefs.volume*100)}%</span></div>
    <h3>グラフィック</h3>${pills('quality',[['auto','自動'],['high','高画質'],['low','軽量']])}
    <h3>地上の光</h3>${pills('light',[['real','東京の時刻'],['day','昼'],['dusk','夕方'],['night','夜']])}
    <h3>走行時の揺れ</h3>${pills('shake',[['true','あり'],['false','なし']])}
    <h3>手動運転のブレーキ補助</h3>${pills('assist',[['true','あり'],['false','なし']])}
    <p class="note">補助を有効にすると、カーブや駅の手前で自動的に減速します。発車・力行・ドアは手動です。</p>
    <button class="link-row" data-do="help">${icon('CircleHelp',17)}遊び方と操作</button>
    <button class="link-row" data-do="credits">${icon('Info',17)}データ出典・ライセンス</button>`,'settings')
}
export function help(){
  modal('遊び方と操作',`<div class="guide">
    <h3>出発する</h3><p>路線や地図上の駅を選び、出発駅と行き先を設定します。動いている列車は地図の矢印か「列車一覧」から選べます。乗り込んだ後の走行はシミュレーションです。</p>
    <h3>乗車する</h3><p>自動運転で各停車駅に止まります。ドラッグで見回し、視点ボタンで客室・窓際・運転台・車外・前面を切り替えられます。客室では右上の矢印で号車を移り、「座る」で着席。立っているときは W・A・S・D で車内を歩けます。</p>
    <h3>実位置を参照する</h3><p>実データの列車から乗車した場合、等速の自動運転では駅・駅間の情報を参照し、巡航速度や停車時間を調整します。実際の位置と差が開いた場合や配信が途切れた場合は、シミュレーションを続けます。</p>
    <h3>撮影する</h3><p>事業者名・路線名・記号は架空です。H キーか目のボタンで操作パネルを隠せます。右下の「非公式・個人制作」を押すと操作パネルが再表示されます。</p>
    <h3>運転する</h3><p>ドアを閉め、戸閉表示を確認してから力行します。速度を保つときは惰行へ。駅の手前では目安速度まで減速し、停止位置の前後 1.25 m 以内で停車してドアを開けます。</p>
    <div class="keys">${[
      ['ドア開閉','Space'],['力行側へ','↑ / W'],['ブレーキ側へ','↓ / S'],['惰行に戻す','N'],['非常ブレーキ','B'],
      ['視点を切り替え','V / 1–5'],['見回し・ズーム','ドラッグ・ホイール'],['視点を戻す','R'],['乗車と運転を交代','C'],['速度倍率を変更','T'],
      ['停車駅・路線の高低差','L'],['運行マップと走行を切り替え','G'],
      ['一時停止・再開','P'],['HUD を隠す','H'],['音のオン・オフ','M'],['全画面','F'],['メニュー','Esc']
    ].map(([a,b])=>`<div><span>${a}</span><kbd>${b}</kbd></div>`).join('')}</div>
    <p>運転に慣れるまでは、設定の「ブレーキ補助」を使えます。乗り過ごした場合は停止位置の修正を選択してください。</p>
    <button class="link-row" data-do="credits">${icon('Info',17)}データについて</button></div>`,'help')
}
export function credits(){
  modal('データ出典・ライセンス',`<div class="guide">
    <h3>非公式・個人制作</h3>
    <p>鉄道事業者とは関係のない個人制作のシミュレーターです。ゲーム内の事業者名・路線名・記号は架空です。駅名や経路は東京の地下鉄に基づいています。データ提供元と資料名は正式名称で記載しています。</p>
    <h3>運行情報</h3>
    <p>東京メトロの運行状態は<a target="_blank" rel="noreferrer" href="https://www.tokyometro.jp/unkou/">東京メトロ公式</a>の発表を参照。東京メトロの個別列車位置は配信を受けていません。運行本数と駅間の平均所要時間から推定しています。</p>
    <p>都営の運行情報・位置は東京都交通局・公共交通オープンデータ協議会（<a target="_blank" rel="noreferrer" href="https://api-public.odpt.org/">ODPT</a>、<a target="_blank" rel="noreferrer" href="https://creativecommons.org/licenses/by/4.0/deed.ja">CC BY 4.0</a>、加工）。駅・駅間情報を補間し、非配信区間・欠測時は時刻表から推定します。</p>
    <h3>線路・駅・地図</h3>
    <p>国土交通省「<a href="https://nlftp.mlit.go.jp/ksj/gml/datalist/KsjTmplt-N02-2025.html" target="_blank" rel="noreferrer">国土数値情報（鉄道データ）2025年度版</a>」を加工（CC BY 4.0）。<a target="_blank" rel="noreferrer" href="https://www.openstreetmap.org/copyright">© OpenStreetMap contributors</a>（<a href="https://opendatacommons.org/licenses/odbl/1-0/" target="_blank" rel="noreferrer">ODbL 1.0</a>）。Geofabrik・OpenFreeMap・OpenMapTiles。</p>
    <p>地表標高は<a target="_blank" rel="noreferrer" href="https://maps.gsi.go.jp/development/demtile.html">国土地理院の標高タイル（DEM10B）</a>を加工。都営の駅の深さ・ホーム形式は<a target="_blank" rel="noreferrer" href="https://www.kotsu.metro.tokyo.jp/about/service/aramashi2025/?pNo=14">東京都交通局『都営交通のあらまし2025』</a>を参照。駅間勾配と東京メトロの大部分の深さは推定です。</p>
    <p>上下線ごとの地図上の距離を走行に使い、経路案内には営業キロを使用。各駅の内装、ホーム形状、車両、音響等は公開資料を参考にした独自の再現です。行き先が他社線内の列車は地下鉄の境界駅までを走ります。号車は進行方向の先頭から数えます。</p>
    <h3>素材</h3><p>マテリアル・HDR環境画像は<a href="https://polyhaven.com/" target="_blank" rel="noreferrer">Poly Haven</a>（CC0）。駅の広告や建物の外壁には生成したイメージを使っています。Inter、Noto Sans JP、Barlow Condensed、Lucide、Three.js を使用しています。</p>
    <p>日比谷線などの環境録音は manuke、RutgerMuller、LamaMakesMusic による <a href="https://freesound.org/" target="_blank" rel="noreferrer">Freesound</a> の CC0 素材を加工し、速度と操作に同期した合成音を重ねています。</p>
    <p class="note">非公式のシミュレーターです。実際の乗り換えや運行判断には各社の公式案内をご確認ください。</p></div>`,'credits')
}
