# Office/PDFの再起動後cache

`PersistentDocumentCache::new(directory, max_bytes, environment_revision)` にhost所有の専用directoryを渡し、`PersistentOfficeViewerSession::open` または `PersistentPdfViewerSession::open` を使用する。既存のsession APIはcacheを書き込まない。

DOCX/PPTXを通常のビューア操作で開く場合は `DocumentSession::open_office_with_conversion_cache(source, worker, viewport, cache, cancellation)` を使用できる。再起動後も変換済みPDFを読み込み、指定されたビューポートの初回フレームを描画する。この入口で永続化するのはOffice変換結果で、ページ画像の永続化を使う場合は `PersistentOfficeViewerSession` を選ぶ。

Office（DOCX/PPTX）は変換PDFと診断情報、PDF/Officeの描画はpageとscaleごとのRGBA artifactを保存する。XLSXは既存spreadsheet sessionを使う。`conversion_cache_hit()` と renderの戻り値 `(page, hit)` で再利用を確認できる。PDFのgeometry/outline取得のdecodeは毎回実行し、`artifact()` / `outline()` から取得できる。変換とrasterを再利用する。cache自体はsourceやlive sessionを保持せず、sessionをdropするとmemoryを解放する。

描画は既存sessionの容量制限付きLRUを先に参照し、memoryにない場合だけdiskを読む。diskから復元したpageも同じLRUへ登録する。renderの `hit` はmemoryまたはdiskの再利用を表し、`clear()` 後も開いたsessionのmemory cacheは保持する。memory容量を0にした場合はdisk経路を使用する。

内容・URI/revision/MIME/format・KDV/schema/engine版・worker実体/設定が変わればmissになる。page/scale/renderer limitsも描画keyに含む。Officeはmemory hit前にもworker実体SHA256を確認し、変更時にlive LRUを破棄する。disk page keyにも描画時のworker実体SHA256を含め、描画前後の指紋が異なる場合はI/Oエラーを返し保存しない。hostは外部font、viewportや描画環境に影響する設定が変わるたびに、空でない `environment_revision` を更新する。

directoryは他用途と共有しない。Unixでは0700で作成/保護し、Windowsのprivate ACLはhostが設定する。ファイルはsource名を含まないSHA256 keyで保存するが、artifactには文書内容が含まれるため、機密入力の保存可否・保存期間・削除UI・disk encryption・バックアップ除外はhostが所有する。hostが永続化を許可しない入力には既存session APIを使う。

保存先は構築時に作成・検査してcanonicalizeした物理絶対pathへ固定する。構築後のprocess cwd変更や祖先symlinkの付け替えでもload/save/clearの対象は変わらない。最終要素のsymlinkは拒否する。macOSのengine指紋は、dyldの起動imageにあるMach-O build UUIDをSHA256で識別する。通常のApple linkerは出力内容からUUIDを生成するため、描画依存を含む再buildで旧artifactを無効化し、起動中のatomic更新後も旧processは元の指紋を保持する。custom linkerも変更されたbuildに固有UUIDを生成する必要がある。UUID欠損・ゼロ・不正metadataは明示I/O InvalidDataとして返す。Linuxは/proc/self/exeから実行中imageを読み、worker実体のSHA256は全platformで維持する。

KDVは本体128MiB・metadata 1MiBの上限を強制し、prefix 8byteとheader 72byteを別に確保する。総容量上限には付加情報も含む物理保存サイズを数えるため、128MiBの本体にはその付加情報分の容量も必要となる。他プロセスと排他し、同じdirectory内のtemporary fileから原子書込する。欠損はmiss、破損/checksum不一致・容量超過・I/O失敗は `PersistentCacheError` として返す。破損時のclear/retry方針はhostが明示的に決める。暗黙の再変換は行わない。`clear()` は同時利用と排他してartifactを削除し、既に開いたsessionは有効なままとする。

書込中のprocess強制終了で残ったtemporary fileも容量に含む。容量不足時にはhostが `clear()` を実行して残存fileも除去できる。内容を自動削除するevictionや、hostの許可なしの再変換は行わない。

独立プロセス回帰は `persistent_cache_contract`。実workerを使ったPDF/DOCX/PPTXのcold、同一process close/reopen、独立process restart、およびrevision変更時missを検証し、restartのconversion/raster再実行がないことをtraceで確認する。元のsource/preflight/ページ/描画制約はhit時にも適用する。

Office変換も出力取得後にworkerを含むキーを再計算し、開始時と異なる場合は変換結果の保存・cache hit返却をI/Oエラーで拒否する。PDFページの永続保存が失敗した場合はlive LRUからも破棄し、同sessionでの再試行に保存処理と型付きエラーを適用する。空き容量確保後は再試行で保存できる。

初回open中のタブを閉じるホストは、文書ごとに `OfficeWorkerCancellation::new()` を作り、`DocumentSession::open_office_with_cancellation` に渡す。別スレッドから同じハンドルの `cancel()` を呼ぶと、進行中のDOCX/PPTX変換またはXLSX openのworkerを終了・回収する。openが返す `DocumentSessionError::Office(error)` の `error.is_open_cancelled()` で取消を判定できる。すでにopenが正常終了した文書は返されたsessionをcloseする。次に開く文書には新しいハンドルを割り当てる。
