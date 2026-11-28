# ビルド生成物の容量管理

`just clean` は `target` を削除します。buildなどの開始時に `target` が40 GiBを超えていれば、削除してから実行します。

`just coverage-focus` は局所計測用です。全体のcoverage検査は別途実行します。
