# Claude Team Doc

AI 組織によるドキュメントチームを作成し、協業してタスクを完遂するコマンドラインツール

## 概要

各エージェントが協力して、ユーザの要求を要件定義・詳細設計を行い、ドキュメントを作成します。

## エージェント構成

- **Brain**: ワークフロー管理エージェント
- **ARCH**: アーキテクト
- **DB**: データベースエンジニア
- **DEV**: アプリケーション開発者

## 技術スタック

- Rust
- Claude Code CLI
- tmux

## セットアップ

1. リポジトリをクローン

```bash
git clone <repository-url>
cd claude_team_doc
```

2. 依存関係をインストール

```bash
cargo build
```

3. 環境変数を設定

```bash
cp .env.example .env
# .envファイルを編集して必要な環境変数を設定
```

## 使用方法

### 基本コマンド

```bash
# ツールの初期化（Claude Code カスタムフック作成）
claude-team-doc setup

# エージェントチームの起動
claude-team-doc start

# セッション名を指定してチーム起動
claude-team-doc start --session my-project

# 権限チェックをスキップしてチーム起動（開発時のみ）
claude-team-doc start --dangerously-skip-permissions

# エージェントへメッセージ送信(基本的には、brainのみに送る)
claude-team-doc send brain "要件定義を開始してください"
claude-team-doc send arch "システム設計を検討してください"
claude-team-doc send db "データベース設計を作成してください"
claude-team-doc send dev "実装計画を立ててください"

# セッション名を指定してメッセージ送信
claude-team-doc send --session my-project brain "タスクを開始してください"

# ログの表示
claude-team-doc logs

# 特定のエージェントのログを表示
claude-team-doc logs --agent brain

# tmuxセッションに接続
claude-team-doc attach --session-name claude_team_doc

# エージェントチームの停止
claude-team-doc stop

# 特定のセッションを停止
claude-team-doc stop --session-name my-project
```

### オプション

- `--verbose`, `-v`: 詳細なログを出力
- `--help`, `-h`: ヘルプメッセージを表示
- `--version`: バージョン情報を表示

## 開発

### コーディング規約

- TDD を採用するため、生成するコードは単体テストのコードから始める
- エラー文言・ハンドリングは、`./src/error`に**必ず**まとめ、共通で利用する
- 環境変数は、`.env`から取得し、`./src/config`でインポートする
- config はエントリーポイントで初期化し、初期化に失敗した場合はクラッシュする
- プロジェクトで使うコマンドは、`Makefile`にまとめる

### テスト実行

```bash
make test
```

## ライセンス

MIT License
