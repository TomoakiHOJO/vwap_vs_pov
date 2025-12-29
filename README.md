# Execution Algorithm Simulator: VWAP vs POV

(経済工学II レポート課題: アルゴリズム取引戦略の比較検証)

本リポジトリは、東京大学工学部「経済工学II」の第3回レポート課題に関連する実証分析コードを含んでいます。
Rust言語を用いて、典型的な執行アルゴリズムである **VWAP (Volume Weighted Average Price)** 戦略と **POV (Percentage of Volume)** 戦略の挙動をシミュレーションし、そのパフォーマンス特性を比較・検証しました。

## プロジェクトの概要 (Overview)

過去の統計データと当日の市場状況が乖離した（予測が外れた）シナリオにおいて、どちらの戦略がよりベンチマーク（市場VWAP）への追従性が高いかを検証するモンテカルロ・シミュレータです。

単純なランダムウォークではなく、市場の微細構造（Market Microstructure）やトレンド成分を考慮した確率モデルを採用しています。

## 検証シナリオ: "The Afternoon Spike"

市場環境として以下のシナリオを設定し、アルゴリズムの適応力をテストしました。

1. **市場環境:**
* 前半は過去の統計（U字型カーブ）通りに推移。
* **後半 (t > 200) に突発的なボラティリティの上昇と出来高の急増（ニュース発生）** が発生。


2. **比較対象:**
* **VWAP戦略 (Predictive):** 過去の統計に基づいた「予測ボリュームカーブ」に従って注文スケジュールを固定する。当日の急変を知らない。
* **POV戦略 (Adaptive):** 市場の瞬間の出来高に対し、常に一定比率（5%）で関与し続ける。予測を持たず、実勢に追随する。



## シミュレーションモデル詳細 (Model Details)

本シミュレーションでは、現実の市場乖離を再現するため、以下の制約を導入しています。

* **時系列相関 (Autocorrelation):**
出来高はホワイトノイズではなく、マルコフ連鎖的なトレンド成分を持つモデルで生成（ボラティリティ・クラスタリングの再現）。
* **単元株制約 (Round Lot):**
100株単位でのみ発注可能。端数処理によるトラッキングエラーを発生させる。
* **スプレッドコスト (Spread Cost):**
ベンチマークは仲値 (Mid Price) とするが、実際の購入は最良気配値 (Ask Price) で行う。これにより、理論値と実効値の不可避な乖離を評価する。

## 動作要件 (Requirements)

* Rust (cargo) 環境
* Tested on: `rustc 1.xx.x`


* Dependencies
* `rand = "0.8"`



## セットアップと実行方法 (Usage)

### 1. リポジトリのクローン

```bash
git clone https://github.com/TomoakiHOJO/vwap_vs_pov.git
cd vwap_vs_pov

```

### 2. シミュレーションの実行

```bash
cargo run --release

```

## 実行結果の例 (Output Example)

```text
=== Simulation: Round Lot & Spread Constrained ===
Benchmark (Mid VWAP): 1024.50
--------------------------------------------------
VWAP Strategy (Predictive)
  Avg Price: 1018.30
  Diff:      -6.20
  -> Result: Failed to capture the afternoon volume spike.
--------------------------------------------------
POV Strategy (Adaptive)
  Avg Price: 1024.55
  Diff:      +0.05
  -> Result: Successfully tracked the benchmark despite the spike.
--------------------------------------------------
Note: POV Diff is not 0.00 due to round-lot constraints and spread.

```
