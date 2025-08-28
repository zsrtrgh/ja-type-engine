
# ja-type-engine

[![npm version](https://badge.fury.io/js/ja-type-engine.svg)](https://badge.fury.io/js/ja-type-engine)

`ja-type-engine`は、日本語のかな文字列をローマ字に変換し、タイピングアプリケーションのコアロジックを提供するWebAssemblyライブラリです。Rustで書かれており、高速なパフォーマンスを実現します。たぶん。

## ✨ 特徴

- **高速な変換**: RustとWebAssemblyにより、かな→ローマ字変換をネイティブに近い速度で実行します。たぶん。
- **豊富なローマ字対応**: 「っ」や「ん」の文脈に応じた変換はもちろん、「てぃ」(`thi`)や「ふぁ」(`fa`)のような特殊な入力にも対応しています。
- **シンプルなAPI**: JavaScriptから直感的に使えるシンプルなAPIを提供します。
- **軽量**: パッケージサイズが小さく、Webフロントエンドでの利用に最適です。

---

## 📦 インストール

npmまたはお好みのパッケージマネージャを使ってインストールします。

```bash
pnpm install ja-type-engine
```

-----

## 🚀 使い方

Viteなどのモダンなフロントエンド環境で簡単に利用できます。

example
```javascript
import { Word,kanaToRoman } from 'ja-type-engine';

function main() {
  // --- Wordクラスの利用例 ---
  const word = new Word("とうきょうとっきょきょかきょく");

  console.log(word.romanAll); // => "toukyoutokkyokyokakyoku"

  // キー入力をシミュレート
  word.typed('t');
  word.typed('o');
  word.typed('u');

  console.log(word.romanTyped);   // => "tou"
  console.log(word.romanUntyped); // => "kyoutokkyokyokakyoku"

  // --- kanaToRoman関数の利用例 ---
  const candidates = kanaToRoman("がっこう");
  console.log(candidates);
  // => [["ga"], ["kka", "kko", ...], ["u","wu","whu"]]
}

main();
```

vite.config.js
```javascript:vite.config.js
import { defineConfig } from 'vite';
import wasm from "vite-plugin-wasm";
import topLevelAwait from "vite-plugin-top-level-await";

export default defineConfig({
  plugins: [wasm(), topLevelAwait()],
});
```

-----

## 📖 APIリファレンス

### `Word`クラス

タイピングの状態を管理するメインクラスです。

#### `new Word(kana: string)`

新しいタイピングインスタンスを作成します。

  - **`kana`**: お題となるひらがなの文字列。

#### `.typed(key: string): TypedResult`

1文字のキー入力を処理し、状態を更新します。

  - **`key`**: 入力された文字（例: `'a'`, `'k'`）。
  - **戻り値**: `TypedResult`オブジェクト `{ isMiss: boolean, isFinish: boolean }`。

#### プロパティ (ゲッター)

  - **`.example: string`**: 表示用のお題文字列（コンストラクタで渡した`kana`と同じ）。
  - **`.romanAll: string`**: 現在のパターンに基づいた、お題全体のローマ字。
  - **`.romanTyped: string`**: タイプ済みのローマ字部分。
  - **`.romanUntyped: string`**: これからタイプするローマ字部分。
  - **`.nextKey: string | undefined`**: 次に入力すべき文字。完了時は`undefined`。

### `kanaToRoman(kana: string): any`

かな文字列を、ローマ字候補の配列（`string[][]`）に変換します。戻り値はJavaScriptのオブジェクトとして扱えます。

  - **`kana`**: 変換したいかな文字列。
  - **戻り値**: 各かな文字に対応するローマ字候補の配列（例: `[["ko", "co"], ["n", "nn"], ...]`）。

-----

## 📜 ライセンス

このライブラリは CC0-1.0 (パブリックドメイン) です。どうぞご自由にお使いください。
