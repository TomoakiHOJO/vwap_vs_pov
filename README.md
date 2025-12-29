# 経済工学II レポート課題: アルゴリズム取引戦略シミュレータ (VWAP vs POV)

本リポジトリは、経済工学IIの第3回レポート課題「VWAP, TWAP 以外のアルゴリズム取引戦略」に関連する実証分析コードを含んでいます。
Rust言語を用いて、典型的な執行アルゴリズムである **VWAP (Volume Weighted Average Price)** 戦略と **POV (Percentage of Volume)** 戦略の挙動を比較・検証しました。

## プロジェクトの概要

過去の統計データと当日の市場状況が乖離した（予測が外れた）シナリオにおいて、どちらの戦略がよりベンチマーク（市場VWAP）への追従性が高いかを検証するシミュレータです。

### 検証シナリオ: "The Afternoon Spike"
- **市場環境:** - 前半は過去の統計（U字型カーブ）通りの推移。
  - **後半 (t > 200) に突発的なボラティリティの上昇と出来高の急増が発生**するシナリオを設定。
- **比較対象:**
  1. **VWAP戦略 (Predictive):** 過去の統計に基づいた「予測ボリュームカーブ」に従って注文スケジュールを固定する。当日の急変を知らない。
  2. **POV戦略 (Adaptive):** 市場の瞬間の出来高に対し、常に一定比率（5%）で関与し続ける。予測を持たず、実勢に追随する。

## 前提条件 (Requirements)

- Rust (cargo) 環境
- 依存クレート: `rand`

## セットアップと実行方法

### 1. リポジトリのクローン
```bash
git clone [https://github.com/TomoakiHOJO/vwap_vs_pov.git](https://github.com/TomoakiHOJO/vwap_vs_pov.git)
cd vwap_vs_pov
cargo run
