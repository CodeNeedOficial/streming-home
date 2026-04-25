# Streaming Home

Plataforma local e auto-hospedada para catalogar e assistir seus vídeos pessoais
a partir do navegador ou da TV (via web). Monorepo com **React + Vite + TypeScript**
no frontend, **Rust + Axum** no backend e **SQLite** como banco, tudo executado
com **Docker Compose**.

```
streming-home/
├── frontend/          React + Vite + TypeScript
├── backend/           Rust + Axum
├── docker/            Dockerfiles e nginx.conf
├── media/             Pasta montada nos containers como /media
├── docker-compose.yml
└── README.md
```

## Como funciona

- Você cadastra **bibliotecas** (diretórios) apontando para pastas de vídeo.
- O backend escaneia recursivamente, detecta arquivos `.mp4`, `.mkv`, `.webm`,
  `.mov`, `.avi`, `.rmvb` e grava metadados em SQLite.
- O frontend lista, busca e toca os vídeos usando `<video controls>` sobre o
  endpoint `/videos/:id/stream`, que suporta **Range Requests** (seek, pause,
  retomada do buffer).
- Por segurança, o backend não expõe nada fora dos diretórios cadastrados, e
  todos os caminhos são canonicalizados (sem `../`).

## Limitação importante sobre pastas locais

O Docker **não** tem acesso automático a qualquer pasta do seu sistema. O
backend roda dentro de um container, então ele só consegue ler o que foi
explicitamente montado. Para simplificar, o `docker-compose.yml` monta a pasta
local `./media` como `/media` dentro do container (em modo somente leitura).

Consequência prática:

- **Coloque ou faça link simbólico dos seus vídeos em `./media/`** dentro deste
  repositório (ou ajuste o `docker-compose.yml` para montar outras pastas).
- No frontend, ao cadastrar uma biblioteca, use caminhos **dentro de `/media`**,
  por exemplo: `/media/filmes`, `/media/series/drama`.
- O backend rejeita qualquer caminho que não esteja sob `MEDIA_ROOT` (`/media`
  por padrão), o que previne ataques de path traversal e "vazamento" do
  container.

### Exemplo de organização

```
./media/
├── filmes/
│   ├── ferias-2024.mp4
│   └── aniversario.mkv
└── shows/
    └── festival.webm
```

Se você quiser montar outra pasta do host (ex.: um HD externo), edite o volume
no `docker-compose.yml`:

```yaml
    volumes:
      - /mnt/hd-externo:/media:ro
      - backend-data:/data
```

## Executando com Docker Compose

Pré-requisitos: Docker e Docker Compose v2.

```bash
# Na raiz do repositório:
docker compose up --build
```

Depois:

- Frontend: <http://localhost:3000>
- API: <http://localhost:8080>

O banco SQLite fica no volume nomeado `backend-data` (não é perdido entre
reinícios). O diretório `./media` do host é montado em `/media` dentro do
backend em modo somente leitura.

### Primeira execução — passo a passo

1. Copie (ou crie links simbólicos) dos seus vídeos para `./media/`.
2. Suba os containers: `docker compose up --build`.
3. Abra <http://localhost:3000> e vá em **Configurações**.
4. Cadastre a biblioteca, por exemplo: `/media` ou `/media/filmes`.
5. Clique em **Escanear agora** (ou volte para a tela inicial e use **Escanear
   novamente**).
6. Os vídeos aparecem na lista — clique para tocar.

## Desenvolvimento local (sem Docker)

### Backend

```bash
cd backend
export MEDIA_ROOT=$(pwd)/../media
export DATABASE_URL="sqlite://$(pwd)/streaming-home.db"
cargo run
```

API em `http://localhost:8080`.

### Frontend

```bash
cd frontend
npm install
npm run dev
```

Vite roda em `http://localhost:5173` e faz proxy de `/api` para
`http://localhost:8080` (configurável via `VITE_API_PROXY_TARGET`).

## API REST

Base URL: `http://localhost:8080` (direta) ou `http://localhost:3000/api`
(através do nginx do frontend).

| Método | Rota                     | Descrição                                          |
| ------ | ------------------------ | -------------------------------------------------- |
| GET    | `/health`                | Healthcheck                                        |
| GET    | `/videos`                | Lista vídeos. Suporta `?q=termo` e `?library_id=…` |
| GET    | `/videos/:id`            | Metadados de um vídeo                              |
| GET    | `/videos/:id/stream`     | Fluxo HTTP com suporte a `Range`                   |
| GET    | `/libraries`             | Lista bibliotecas cadastradas                      |
| POST   | `/libraries`             | Cadastra uma biblioteca `{"path": "/media/..."}`   |
| DELETE | `/libraries/:id`         | Remove uma biblioteca (cascade nos vídeos)         |
| POST   | `/scan`                  | Escaneia todas as bibliotecas                      |

### Exemplos

```bash
# Health
curl http://localhost:8080/health

# Cadastrar biblioteca
curl -X POST http://localhost:8080/libraries \
  -H "Content-Type: application/json" \
  -d '{"path": "/media/filmes"}'

# Listar bibliotecas
curl http://localhost:8080/libraries

# Escanear
curl -X POST http://localhost:8080/scan

# Listar vídeos com busca
curl "http://localhost:8080/videos?q=aniversario"

# Obter metadados de um vídeo
curl http://localhost:8080/videos/<UUID>

# Streaming com Range (primeiro 1 MB)
curl -H "Range: bytes=0-1048575" \
  http://localhost:8080/videos/<UUID>/stream -o /dev/null

# Remover biblioteca
curl -X DELETE http://localhost:8080/libraries/<UUID>
```

## Variáveis de ambiente do backend

| Variável                | Padrão                              | Descrição                                    |
| ----------------------- | ----------------------------------- | -------------------------------------------- |
| `BIND_ADDR`             | `0.0.0.0:8080`                      | Endereço de bind                             |
| `DATABASE_URL`          | `sqlite:///data/streaming-home.db`  | String de conexão SQLite                     |
| `MEDIA_ROOT`            | `/media`                            | Raiz permitida para bibliotecas              |
| `CORS_ALLOWED_ORIGINS`  | `http://localhost:5173,3000,…`      | Origens permitidas (separadas por vírgula)   |
| `RUST_LOG`              | `info,sqlx=warn`                    | Filtro de log                                |

## Segurança (versão inicial)

- **Path traversal**: todo caminho de biblioteca é canonicalizado via
  `std::fs::canonicalize` e rejeitado se não estiver sob `MEDIA_ROOT`.
- **Streaming**: antes de abrir um arquivo, o backend valida de novo que o
  caminho canonicalizado fica dentro de alguma biblioteca ainda cadastrada.
- **CORS**: apenas origens do frontend local.
- **Volume montado somente leitura**: `./media:/media:ro`.

> **Não há autenticação nessa versão.** Use apenas na sua rede local. Não
> exponha na internet pública sem colocar um proxy com autenticação na frente.

## Arquitetura do backend

```
backend/src/
├── main.rs              bootstrap Axum, CORS, logs
├── state.rs             AppState compartilhado
├── error.rs             AppError + IntoResponse
├── database/mod.rs      pool SQLite + CREATE TABLE
├── models/              Library, Video (structs FromRow)
├── services/
│   ├── paths.rs         validação e canonicalização de caminhos
│   ├── scanner.rs       walkdir + upsert + remoção de órfãos
│   └── streamer.rs      Range parser + resposta com seek
└── routes/
    ├── health.rs
    ├── libraries.rs
    ├── videos.rs        list/get/stream
    └── scan.rs
```

## Próximos passos

Para quem quiser evoluir o projeto:

- **Autenticação** (login único, OIDC, ou simples senha em cookie).
- **Thumbnails** gerados por **FFmpeg** na hora do scan.
- **Duração** lida via FFprobe (hoje a duração é calculada no cliente quando o
  `<video>` carrega o `metadata`).
- **Transcodificação sob demanda** para formatos que o navegador não toca
  nativamente (MKV/HEVC).
- **HLS / DASH** para adaptação de bitrate.
- **Multiusuário**: progresso de exibição, coleções, favoritos.
- **Acesso remoto** seguro com **Tailscale** (ou WireGuard) em vez de expor
  porta pública.
- Subtítulos (`.srt`/`.vtt`) lidos do mesmo diretório do vídeo.
