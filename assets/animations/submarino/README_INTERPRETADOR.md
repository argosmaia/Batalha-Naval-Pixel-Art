# Submarino — pacote de animação

Pacote implementado a partir do prompt fornecido para o submarino 3x1.

## Grade lógica

- Orientação principal: horizontal
- Tamanho: 3 casas x 1 casa
- Cell size: 128x128px
- Canvas horizontal: 384x128px
- Fundo: transparente

## Conteúdo

- `base/submarino_base.png`
- `base/submarino_base_vertical.png`
- `reveal/`: 16 frames PNG
- `hit/casa_1/`: 12 frames PNG
- `hit/casa_2/`: 12 frames PNG
- `hit/casa_3/`: 12 frames PNG
- `damage/`: 3 overlays permanentes
- `sink/`: 18 frames PNG
- `manifest.json`

## Uso no interpretador do jogo

1. Se o submarino está oculto, não desenhe nada.
2. Ao descobrir pela primeira vez, execute `animations.reveal`.
3. Após o reveal, desenhe `base/submarino_base.png`.
4. Ao acertar uma casa, execute `animations.hit_by_cell[N]`.
5. Após o hit, ative `damage_overlays[N]`.
6. Quando todas as 3 casas forem atingidas, execute `animations.sink`.

## Observação

Os frames foram gerados programaticamente a partir da referência visual enviada, então são consistentes em tamanho, alinhamento e nomenclatura para uso direto no Rust.
