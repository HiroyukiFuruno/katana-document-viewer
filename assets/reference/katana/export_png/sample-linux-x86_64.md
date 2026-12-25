# Linux x86_64 PNG参照の出典

- 生成元: KatanA v0.22.50、コミット `3fe40f42956e18f6458d787671f4d05a6c09de24`。
- 手順: KatanAルートから `scripts/screenshot/generate-sample-export-reference.sh` を別の出力先に2回実行。リクエストは同コミットの `sample-canonical-export-reference.json`。KDVで生成した画像は使用しない。
- 環境: Ubuntu 24.04 x86_64（`20261129.29.1`）、Rust 1.100.1。フォントなどの詳細は [独立生成の実行結果](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/50396140774) の `inputs.txt` に記録。
- 入力: `assets/fixtures/katana/sample.md`、SHA-256 `489360a81d60af20d67f8ea47e251732a194983431ea1ab261627490cc9009e1`。
- 出力: 1280 × 19191 px。2回の元PNGはバイト単位で一致。SHA-256 `4c214167792e1dcb5d36a737d74c37d6fc2d5918c38b1e06125275d113424bd9`。
- 適用: Linux x86_64のPNG出力検証のみ。既存の `sample.png`、本文プレビュー参照、採点方法、合格基準95点は変更しない。
