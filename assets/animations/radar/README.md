# radar_naval

Asset de radar naval 1x1 para jogo de batalha naval em Rust.

## Conteúdo
- `frames/radar_naval_01.png` até `frames/radar_naval_28.png`
- `manifest.json`
- `preview/radar_naval_spritesheet_horizontal.png`

## Uso sugerido
1. Leia o `manifest.json`.
2. Carregue os frames na ordem do campo `order`.
3. Avance o índice pelo tempo: `frame_index = (elapsed / frame_timer) % frame_count`.
4. Renderize com filtro `Nearest`.
5. Use o radar como efeito visual. A regra de detecção deve ficar no módulo de lógica do jogo.
6. Para gameplay, escaneie uma área 4x4 centralizada na célula ativada e retorne apenas contato/número de contatos, sem revelar posição exata.
