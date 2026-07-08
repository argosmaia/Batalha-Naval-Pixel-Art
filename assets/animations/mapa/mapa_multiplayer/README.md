# Batalha Naval 2v2 Map Pack

Asset principal:
- map_2v2_base.png

Dimensões:
- Canvas: 1920x1080 px
- Grade jogável: 20x20
- Tiles: 40x40 px
- Origem da grade: x=560, y=140
- Área jogável: 800x800 px

Uso:
- O PNG não possui texto, navios, tiros, explosões, HUD ou botões.
- Coordenadas A-T e 1-20 devem ser renderizadas pelo jogo.
- Para posicionar sprites:
  x = 560 + coluna_zero_based * 40
  y = 140 + linha_zero_based * 40

Animação:
- Use animation/full_map_loop/*.png para animar o mapa completo.
- Ou use animation/water_only_loop/*.png e sobreponha:
  layers/map_2v2_grid_overlay.png
  layers/map_2v2_metal_frame.png
