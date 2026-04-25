#!/usr/bin/env bash
# Converte arquivos .avi/.rmvb em MEDIA_ROOT para .mp4 (H.264/AAC),
# tocáveis em qualquer navegador. Originais são renomeados para *.bak
# para que o scanner do backend os ignore.
#
# Uso:
#   MEDIA_ROOT=./media ./scripts/convert-legacy-videos.sh
#   CRF=20 PRESET=slow ./scripts/convert-legacy-videos.sh   # qualidade maior
#
# Variáveis:
#   MEDIA_ROOT  raiz da biblioteca (default: ./media)
#   CRF         qualidade do x264, 18-28, menor = melhor (default: 22)
#   PRESET      preset do x264 (default: medium)

set -euo pipefail

MEDIA_ROOT="${MEDIA_ROOT:-./media}"
CRF="${CRF:-22}"
PRESET="${PRESET:-medium}"

if ! command -v ffmpeg >/dev/null 2>&1; then
  echo "ffmpeg não encontrado. Instale com: sudo pacman -S ffmpeg" >&2
  exit 1
fi

if [[ ! -d "$MEDIA_ROOT" ]]; then
  echo "MEDIA_ROOT não existe: $MEDIA_ROOT" >&2
  exit 1
fi

converted=0
skipped=0
failed=0

while IFS= read -r -d '' src; do
  base="${src%.*}"
  dst="${base}.mp4"

  if [[ -f "$dst" ]]; then
    echo "[skip] já existe: $dst"
    skipped=$((skipped + 1))
    continue
  fi

  echo "[conv] $src"
  if ffmpeg -hide_banner -loglevel error -stats -nostdin -i "$src" \
      -c:v libx264 -preset "$PRESET" -crf "$CRF" -pix_fmt yuv420p \
      -c:a aac -b:a 160k \
      -movflags +faststart \
      "$dst"; then
    mv -- "$src" "${src}.bak"
    converted=$((converted + 1))
    echo "[ok]   $dst"
  else
    echo "[fail] $src" >&2
    rm -f -- "$dst"
    failed=$((failed + 1))
  fi
done < <(find "$MEDIA_ROOT" -type f \( -iname '*.avi' -o -iname '*.rmvb' \) -print0)

echo ""
echo "Resumo: convertidos=$converted pulados=$skipped falhas=$failed"
echo "Originais renomeados para *.bak (scanner ignora)."
echo "Próximo passo: aperte 'Rescanear' em Configurações ou rode POST /scan."
