<h1 align="center">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/cover.webp">
  <img src="media/cover-motion.webp" width="1080" alt="Vidinovi para War Thunder. Instrumentos de vuelo, repetición de una batalla, ficha de un misil y visor de aviones en 3D.">
</picture>
</h1>

<p align="center">
  <b>Vidinovi es un programa gratuito de Windows para los jugadores de War Thunder.</b><br>
  Abre tus batallas terminadas como repeticiones en 3D. También incluye una referencia de vehículos y un overlay para el juego.
</p>

<p align="center">
  <a href="#instalación"><strong>Descargar para Windows</strong></a> &nbsp; · &nbsp; <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <b>Español</b>
</p>

<p align="center">
  <a href="#overlay">Overlay</a> &nbsp; · &nbsp; <a href="#repeticiones">Repeticiones</a> &nbsp; · &nbsp; <a href="#referencia">Referencia</a> &nbsp; · &nbsp; <a href="https://ko-fi.com/reoptima"><img src="media/ko-fi.png" width="154" alt="Apoyar el desarrollo en Ko-fi"></a>
</p>

**Vidinovi Live** es un programa aparte, más pequeño, que solo incluye ese mismo overlay.

**Ninguno de los dos programas** lee ni cambia nunca la memoria del juego, ni le introduce código, ni le envía entrada alguna. Ninguno tiene cuenta ni te pide iniciar sesión.

Los fragmentos del código que lee los datos del juego, encuentra su ventana y comprueba qué teclas están pulsadas están en [`source`](source/).

**Normas de Gaijin.** Gaijin no revisa ni aprueba programas de terceros. Su community manager [escribió el 9 de junio de 2026](https://forum.warthunder.com/t/custom-localhost-map-for-air-sim/331827/8) que, en general, se permite usar los datos que el propio juego ofrece en tu equipo, siempre que el overlay no se parezca a un ESP, es decir, que no revele enemigos ocultos. El overlay no muestra dónde están los jugadores del equipo enemigo y no marca nada en el mapa del juego. Cualquier función puede eliminarse a petición de Gaijin.

## Overlay

El overlay muestra los instrumentos del avión, los avisos sobre los límites de vuelo y las estadísticas de la sesión. Puedes elegir qué datos aparecen durante el vuelo, en el marcador y en la pantalla de selección de vehículo.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/layout.webp">
  <img src="media/layout-motion.webp" width="900" alt="El editor de distribución muestra los instrumentos primero en columna y luego en fila sobre una imagen de ejemplo.">
</picture>

- **Instrumentos del avión.** Puedes ver la velocidad, la altitud, la carga del piloto y el tiempo de vuelo que queda al ritmo de consumo actual, entre otros datos.
- **Distribución.** Puedes mover los instrumentos por separado o agruparlos en filas o columnas. El editor permite ajustar el tamaño y la transparencia y ver el resultado con datos de ejemplo.
- **Preajustes.** El overlay puede cambiar de distribución automáticamente al entrar en una batalla realista aérea o terrestre.
- **Modo streamer.** Oculta los apodos de los jugadores, las etiquetas de escuadrón y los números de batalla en el overlay, en las repeticiones y en las listas de batallas. Se activa en los ajustes.

### Contador de sesión

El contador registra las batallas, victorias, bajas y muertes desde el inicio de la sesión. Puedes dejarlo visible en vuelo o mostrarlo en el marcador al mantener pulsada la tecla **Tab**.

<p align="center"><img src="media/session.webp" width="540" alt="El contador de sesión en el marcador con las bajas, las muertes, las batallas y el porcentaje de victorias."></p>

### Estadísticas de los jugadores

Las estadísticas de los jugadores están desactivadas y ninguno de los dos programas las recopila. Si quieres ver en el overlay las victorias, el K/D y otros números públicos de los jugadores de tu batalla, hay una [extensión de navegador aparte](https://github.com/Reoptima/vidinovi-statistics) que instalas tú y un interruptor en los ajustes. La extensión pregunta a los servidores de Gaijin desde tu cuenta y Gaijin no la ha aprobado, así que lee primero su página. El resto del overlay funciona sin ella.

## Repeticiones

Vidinovi busca tus batallas en la carpeta `Replays` del juego. Al abrir una batalla, descarga la repetición completa del servidor. Puedes seguir a todos los jugadores en el mapa o pasar a la vista en 3D desde el avión de un jugador.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/replay.webp">
  <img src="media/replay-motion.webp" width="900" alt="Vista general de la batalla con los nombres de los jugadores y vista desde detrás de un avión en la misma repetición.">
</picture>

La línea de tiempo permite pausar la repetición, cambiar la velocidad de reproducción y volver a cualquier momento de la batalla. La ficha del avión muestra su velocidad, altitud y daños en el momento seleccionado. La vista general del ejemplo se reproduce a velocidad ×4.

### Lanzamientos de misiles

La repetición permite revisar cada lanzamiento por separado. En la vista en 3D se pueden seguir las trayectorias del avión y del misil y ver en qué momento el misil se desvió.

<a href="media/launch.webp">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/launch.webp">
  <img src="media/launch-motion.webp" width="900" alt="Repetición con las trayectorias del avión y del misil. Abrir la imagen a tamaño completo.">
</picture>
</a>

## Referencia

La referencia incluye los aviones, helicópteros y vehículos terrestres de tu instalación de War Thunder. La ficha de cada vehículo muestra sus características y su índice de batalla en cada modo de juego. Desde la ficha puedes abrir el modelo en 3D con texturas.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/cabin.webp">
  <img src="media/cabin-motion.webp" width="900" alt="Modelo exterior del avión con texturas y vista desde la cabina con indicaciones en el visor del casco.">
</picture>

En los aviones compatibles se pueden ver las pantallas de la cabina y las indicaciones en el visor del casco.

### Misiles y bombas

A la izquierda puedes buscar y filtrar las entradas del catálogo. La ficha de la derecha incluye una imagen, datos del juego y gráficos. Puedes añadir la ficha a favoritos sin salir de la página.

<a href="media/card.webp">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/card.webp">
  <img src="media/card-motion.webp" width="900" alt="Catálogo de misiles y bombas con la ficha de un misil y el botón de favoritos. Abrir la imagen a tamaño completo.">
</picture>
</a>

## Instalación

Ambos programas funcionan en Windows 10 y 11 de 64 bits. Elige uno de los instaladores en [Releases](https://github.com/Reoptima/vidinovi/releases).

- **Vidinovi** (`vidinovi-setup.exe`) incluye las repeticiones, la referencia y el overlay.
- **Vidinovi Live** (`vidinovi-live-…-setup.exe`) instala solo el overlay.

Basta con instalar uno de los dos programas. Ambos están disponibles en inglés, ruso, español, alemán y chino simplificado. El programa pide confirmación antes de instalar una actualización. Puedes desactivar la búsqueda automática de actualizaciones en los ajustes.

<details>
<summary>Instalación y actualizaciones</summary>

La instalación se realiza para el usuario actual de Windows sin permisos de administrador. El instalador descarga Microsoft WebView2 si hace falta.

El programa verifica la suma de comprobación del archivo antes de instalar la actualización. También puedes buscar actualizaciones desde los ajustes.

Los instaladores no están firmados con un certificado de pago, por lo que SmartScreen de Windows puede mostrar «Windows protegió su PC». Para continuar, elige «Más información» y después «Ejecutar de todas formas». Cada versión incluye `SHA256SUMS.txt`; puedes comparar con él el instalador descargado, por ejemplo con `Get-FileHash` en PowerShell.

</details>

<details>
<summary>Datos del juego y privacidad</summary>

Vidinovi usa las repeticiones locales para localizar tus batallas y los modelos de tu instalación del juego para mostrarlas. El overlay obtiene los datos de vuelo de la interfaz web local de War Thunder. También lee el registro y los ajustes del juego en tu equipo para saber el modo de la batalla, qué pantalla del juego está abierta, tus resultados, tus teclas y si el propio juego oculta los apodos. Solo lee esos archivos. El overlay no captura la ventana del juego ni sigue el ratón en el juego. Los ajustes se guardan en tu equipo.

Los programas usan la red de dos maneras. Vidinovi descarga la repetición de una batalla desde el servidor de repeticiones del juego cuando abres esa batalla. Si sales de una batalla antes de que termine, ambos programas también leen allí el final de su repetición, para que el contador de sesión sepa si se ganó. Ambos programas consultan GitHub para ver si hay una versión nueva, como máximo una vez al día; puedes desactivarlo en los ajustes. Las ventanas las dibuja Microsoft WebView2, un componente de Windows que hace sus propias consultas a Microsoft.

**Estadísticas de jugadores (opcional).** Hasta que las activas en los ajustes, el programa no abre ningún puerto ni pide estadísticas a nadie. Una vez activadas, escucha en 127.0.0.1:18112 en este equipo y solo responde a la [extensión de navegador](https://github.com/Reoptima/vidinovi-statistics) aparte. Recibe los números públicos ya listos de los jugadores de tu batalla y nunca tu sesión.

</details>

<p align="center">
  <a href="https://github.com/Reoptima/vidinovi/issues">Informar de un error</a>
</p>

<p align="center">
  <a href="https://ko-fi.com/reoptima"><img src="media/ko-fi.png" width="218" alt="Apoyar el desarrollo en Ko-fi"></a>
</p>

<details>
<summary>Derechos</summary>

Copyright © 2026 Reoptima. All rights reserved.

Vidinovi y Vidinovi Live son software propietario de código cerrado. Su uso se rige por el acuerdo de licencia de Vidinovi que acompaña a cada programa; el software y los datos de terceros que incluyen figuran con sus licencias en los avisos de terceros que los acompañan, y ambos textos se abren desde «Acerca de» en cada programa.

War Thunder y las marcas, recursos del juego y propiedad intelectual relacionados pertenecen a Gaijin Entertainment o a sus respectivos titulares. Vidinovi es un proyecto independiente y no está afiliado, respaldado, patrocinado ni aprobado por Gaijin Entertainment.

</details>
