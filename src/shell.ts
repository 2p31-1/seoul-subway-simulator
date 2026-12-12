import {action,icon,identityNotice} from './ui.ts'
export const shell=`
  <section id="hub" aria-label="東京の地下鉄 路線マップ">
    <header id="topbar">
      <div class="brand"><img src="/mark.svg" width="37" height="37" alt=""><div><b>TOKYO SUBWAY</b><span>SIMULATOR</span></div>
        <div class="identity-notice">${identityNotice}</div>
      </div>
      <nav aria-label="メイン">
        <button id="continue" data-do="continue" aria-label="走行に戻る" hidden>${icon('Play',15)}<b>走行に戻る</b><strong>戻る</strong></button>
        <button data-do="map-home" class="current">${icon('MapIcon',17)}<span>路線マップ</span></button>
        <button data-do="status">${icon('Activity',19)}<span>運行状況</span><i id="service-alert" hidden></i></button>
      </nav>
      <div class="tools">
        <button id="online" data-do="status"><i></i><span>接続中</span></button>
        <div class="tokyo-time"><time id="jst"></time><span>JST</span></div>
        <div class="toolset">
          ${action('sound','Volume2','サウンド切り替え（M）',19,'sound')}
          ${action('settings','Settings','設定',19)}
          ${action('help','CircleHelp','遊び方と操作',20)}
          ${action('full','Fullscreen','全画面（F）',19,'full')}
        </div>
      </div>
    </header>
    <div id="geography">
      <canvas id="base-map" aria-hidden="true"></canvas>
      <canvas id="markers" aria-label="東京の地下鉄路線図。駅・列車をクリックして選択できます。"></canvas>
      <div id="shade"></div>
      <div id="hover-map" class="glass" hidden></div>
      <div id="selected-marker"><button data-do="stations"></button></div>
      <div id="panel-anchor">
        <button id="search" class="glass" data-do="search">${icon('Search',18)}<span>駅名・路線名を検索</span><kbd>/</kbd></button>
        <article class="glass" id="card"></article>
        <button id="expand" data-do="expand" class="glass" hidden></button>
      </div>
      <div id="map-flags">
        <button id="positions" class="glass" data-do="trains">${icon('TrainFront',17)}<b>列車一覧</b><span id="live-count"></span>${icon('ChevronRight',15)}</button>
        <button class="glass" data-do="layers" title="地図の表示" aria-label="地図の表示">${icon('Layers',18)}</button>
        <div id="layers" class="glass" hidden></div>
      </div>
      <div id="map-zoom">
        <div class="glass">${action('locate','LocateFixed','選択位置へ移動',19)}${action('fit','Scan','全路線を表示',19)}</div>
        <div class="glass">${action('in','Plus','拡大',21)}${action('out','Minus','縮小',21)}</div>
      </div>
      <div id="scale"></div>
      <div id="map-footer"><a target="_blank" rel="noreferrer" href="https://openfreemap.org/">OpenFreeMap</a> · <a target="_blank" rel="noreferrer" href="https://openmaptiles.org/">© OpenMapTiles</a> · <a target="_blank" rel="noreferrer" href="https://www.openstreetmap.org/copyright">© OpenStreetMap</a> <button data-do="credits">データ出典</button></div>
      <div id="railbar" class="glass" aria-label="路線切り替え"></div>
      <div id="map-key"><span><b class="tri live"></b>実位置を補間 <em id="number-live"></em></span><span><b class="tri"></b>推定列車 <em id="number-model"></em></span></div>
    </div>
  </section>
  <section id="game" hidden></section>
  <div id="loading" hidden><div class="loader"><img width="46" src="/mark.svg" alt=""><strong id="preparing"></strong><span id="loading-message">車両を準備中</span><div><i></i></div><button data-do="cancel-load">キャンセル</button></div></div>
  <dialog id="modal" class="glass" aria-labelledby="dialog-title">
    <div class="dialog-head"><h2 id="dialog-title"></h2>${action('dismiss','X','閉じる',21)}</div>
    <div id="dialog-content"></div>
  </dialog>
  <div id="toast" class="glass" role="status" hidden></div>`
