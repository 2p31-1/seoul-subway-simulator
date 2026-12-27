# ソウル地下鉄シミュレーター

[한국어](README.md) · [開発への参加](CONTRIBUTING.md)

ソウル地下鉄1〜9号線と首都圏電鉄の**38運行系統**を運転できる、Mac向けの3Dシミュレーターです。Rustで書かれ、wgpuのMetalバックエンドで描画します。iPhone・iPad版のソースは [`native/ios`](native/ios/README.md) にあります。鉄道事業者とは関係のない、非公式の個人制作作品です。

![東湖大橋のトラスを渡る3号線の運転台](docs/images/seoul/metal/oksu.png)

## 起動

Metal対応のMac、Xcodeコマンドラインツール、rustupのstableツールチェーンが必要です。リポジトリのルートで実行します。

```sh
./native/metal/scripts/run.sh
```

開始画面で路線・出発駅・方向・時刻を選び、**직접 운전**（運転する）を押します。Spaceでドアを閉め、発車ブザーが鳴り終わったらWで加速、Nで惰行、Sで減速します。停止位置の前後1.25 m以内で止まったらSpaceで開扉できます。操作の一覧は[韓国語版](README.md#조작)にあります。

## 利用条件

自作コードは[MITライセンス](LICENSE)です。画像、マーク、編集音源、地図、運行データは[それぞれの利用条件](ASSETS.md)に従います。

ブラウザで遊べるWeb版（東京の路線を含む）は [`feature/web`](https://github.com/2p31-1/seoul-subway-simulator/tree/feature/web) ブランチにあります。
