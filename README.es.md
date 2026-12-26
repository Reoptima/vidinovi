<h1 align="center">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/cover.webp">
  <img src="media/cover-motion.webp" width="1080" alt="Vidinovi para War Thunder. Instrumentos de vuelo, repetición de una batalla, ficha de un misil y visor de aviones en 3D.">
</picture>
</h1>

<p align="center">
  <b>Vidinovi es un programa gratuito de Windows para los jugadores de War Thunder.</b><br>
  Tiene un overlay para el juego, abre tus batallas terminadas como repeticiones en 3D e incluye una referencia de vehículos.
</p>

<p align="center">
  <a href="https://github.com/Reoptima/vidinovi/releases/latest"><strong>Descargar para Windows</strong></a> &nbsp; · &nbsp; <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <b>Español</b>
</p>

<p align="center">
  <a href="#overlay-solo-los-números-que-quieres">Overlay</a> &nbsp; · &nbsp; <a href="#repeticiones-tus-batallas-en-3d">Repeticiones</a> &nbsp; · &nbsp; <a href="#referencia-vehículos-misiles-y-bombas">Referencia</a> &nbsp; · &nbsp; <a href="#instalación">Instalación</a> &nbsp; · &nbsp; <a href="#juego-limpio-y-privacidad">Juego limpio y privacidad</a>
</p>

<p align="center">
  <a href="https://ko-fi.com/reoptima"><img src="media/ko-fi.png" width="154" alt="Apoyar el desarrollo en Ko-fi"></a>
</p>

Hay dos programas: **Vidinovi** incluye todo lo que sigue y **Vidinovi Live** es solo el overlay. **Ninguno de los dos** lee ni cambia nunca la memoria del juego, ni le introduce código, ni le envía entrada alguna. Ninguno tiene cuenta ni te pide iniciar sesión. [Las normas de Gaijin y qué sale a la red](#juego-limpio-y-privacidad)

## Overlay: solo los números que quieres

El overlay muestra los instrumentos del avión, los avisos sobre los límites de vuelo y las estadísticas de la sesión. Puedes elegir qué datos aparecen durante el vuelo, en el marcador y en la pantalla de selección de vehículo.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/layout.webp">
  <img src="media/layout-motion.webp" width="900" alt="El editor de distribución muestra los instrumentos primero en columna y luego en fila sobre una imagen de ejemplo.">
</picture>

- **Instrumentos del avión.** Puedes ver la velocidad, la altitud, la carga del piloto y el tiempo de vuelo que queda al ritmo de consumo actual, entre otros datos.
- **Distribución.** Puedes mover los instrumentos por separado o agruparlos en filas o columnas. El editor permite ajustar el tamaño y la transparencia y ver el resultado con datos de ejemplo.
- **Preajustes.** El overlay puede cambiar de distribución automáticamente al entrar en una batalla realista aérea o terrestre.
- **Modo streamer.** Oculta los apodos de los jugadores, las etiquetas de escuadrón y los números de batalla en el overlay, en las repeticiones y en las listas de batallas. Se activa en los ajustes.

### Cámbialo en plena batalla con el clic derecho

Con el clic derecho sobre una parte puedes desactivarla, hacerla más grande o más pequeña, o restaurar su lugar y tamaño. En un sitio vacío se abre la lista de todas las partes, y ahí mismo se activan o desactivan. El menú funciona en el editor de distribución y directamente sobre el juego, en «Edición sobre el juego».

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/menu.webp">
  <img src="media/menu-motion.webp" width="720" alt="El contador de sesión se arrastra a otro lugar y el clic derecho abre su menú: desactivar, más grande, más pequeño, restaurar lugar y tamaño.">
</picture>

### Lleva la cuenta de tu sesión

El contador registra las batallas, victorias, bajas y muertes desde el inicio de la sesión. Puedes dejarlo visible en vuelo o mostrarlo en el marcador al mantener pulsada la tecla **Tab**.

<p align="center"><img src="media/session.webp" width="540" alt="El contador de sesión en el marcador con las bajas, las muertes, las batallas y el porcentaje de victorias."></p>

### Estadísticas de los jugadores

Las estadísticas de los jugadores están desactivadas y ninguno de los dos programas las recopila. Si quieres ver en el overlay las victorias, el K/D y otros números públicos de los jugadores de tu batalla, hay una [extensión de navegador aparte](https://github.com/Reoptima/vidinovi-statistics) que instalas tú y un interruptor en los ajustes. La extensión pregunta a los servidores de Gaijin desde tu cuenta y Gaijin no la ha aprobado, así que lee primero su página. El resto del overlay funciona sin ella.

## Repeticiones: tus batallas en 3D

Vidinovi busca tus batallas en la carpeta `Replays` del juego. Al abrir una batalla, descarga la repetición completa del servidor. Puedes seguir a todos los jugadores en el mapa o pasar a la vista en 3D desde el avión de un jugador.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/replay.webp">
  <img src="media/replay-motion.webp" width="900" alt="Vista general de la batalla con los nombres de los jugadores y vista desde detrás de un avión en la misma repetición.">
</picture>

La línea de tiempo permite pausar la repetición, cambiar la velocidad de reproducción y volver a cualquier momento de la batalla. La ficha del avión muestra su velocidad, altitud y daños en el momento seleccionado. La vista general del ejemplo se reproduce a velocidad ×4.

### Sigue el lanzamiento de un misil

La repetición permite revisar cada lanzamiento por separado. En la vista en 3D se pueden seguir las trayectorias del avión y del misil y ver en qué momento el misil se desvió.

<a href="media/launch.webp">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/launch.webp">
  <img src="media/launch-motion.webp" width="900" alt="Repetición con las trayectorias del avión y del misil. Abrir la imagen a tamaño completo.">
</picture>
</a>

## Referencia: vehículos, misiles y bombas

La referencia incluye los aviones, helicópteros y vehículos terrestres de tu instalación de War Thunder. La ficha de cada vehículo muestra sus características y su índice de batalla en cada modo de juego. Desde la ficha puedes abrir el modelo en 3D con texturas.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/cabin.webp">
  <img src="media/cabin-motion.webp" width="900" alt="Modelo exterior del avión con texturas y vista desde la cabina con indicaciones en el visor del casco.">
</picture>

En los aviones compatibles se pueden ver las pantallas de la cabina y las indicaciones en el visor del casco.

### Busca un misil o una bomba

A la izquierda puedes buscar y filtrar las entradas del catálogo. La ficha de la derecha incluye una imagen, datos del juego y gráficos. Puedes añadir la ficha a favoritos sin salir de la página.

<a href="media/card.webp">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="media/card.webp">
  <img src="media/card-motion.webp" width="900" alt="Catálogo de misiles y bombas con la ficha de un misil y el botón de favoritos. Abrir la imagen a tamaño completo.">
</picture>
</a>

## Instalación

Ambos programas funcionan en Windows 10 y 11 de 64 bits. Elige uno de los instaladores de la [última versión](https://github.com/Reoptima/vidinovi/releases/latest).

- **Vidinovi** (`vidinovi-setup.exe`) incluye las repeticiones, la referencia y el overlay.
- **Vidinovi Live** (`vidinovi-live-…-setup.exe`) instala solo el overlay.

Basta con instalar uno de los dos programas. Ambos están disponibles en inglés, ruso, español, alemán y chino simplificado. El programa pide confirmación antes de instalar una actualización. Puedes desactivar la búsqueda automática de actualizaciones en los ajustes.

<details>
<summary>Instalación y actualizaciones</summary>

La instalación se realiza para el usuario actual de Windows sin permisos de administrador. El instalador descarga Microsoft WebView2 si hace falta.

El programa verifica la suma de comprobación del archivo antes de instalar la actualización. También puedes buscar actualizaciones desde los ajustes. Ahí está además «Ofrecer también versiones beta», desactivado de forma predeterminada; desde una beta puedes volver ahí mismo a la versión estable.

Los instaladores no están firmados con un certificado de pago, por lo que SmartScreen de Windows puede mostrar «Windows protegió su PC». Para continuar, elige «Más información» y después «Ejecutar de todas formas». Cada versión incluye `SHA256SUMS.txt`; puedes comparar con él el instalador descargado, por ejemplo con `Get-FileHash` en PowerShell.

</details>

## Juego limpio y privacidad

**Normas de Gaijin.** Gaijin no revisa ni aprueba programas de terceros. Su community manager [escribió el 9 de junio de 2026](https://forum.warthunder.com/t/custom-localhost-map-for-air-sim/331827/8) que, en general, se permite usar los datos que el propio juego ofrece en tu equipo, siempre que el overlay no se parezca a un ESP, es decir, que no revele enemigos ocultos. El overlay no muestra dónde están los jugadores del equipo enemigo y no marca nada en el mapa del juego. Cualquier función puede eliminarse a petición de Gaijin.

**No sirve para informes de errores.** Los números y cálculos de Vidinovi son suyos, no son datos del desarrollador, y pueden ser inexactos. No los uses como prueba en los informes de errores del juego.

Los fragmentos del código que lee los datos del juego, encuentra su ventana y comprueba qué teclas están pulsadas están en [`source`](source/).

**Qué sale a la red:**

| Adónde | Cuándo | Qué se envía |
| --- | --- | --- |
| El servidor de repeticiones del juego | Abres una batalla en Vidinovi. En ambos programas, también si saliste de una batalla antes de que terminara, para que el contador de sesión sepa si se ganó | El número de esa batalla |
| GitHub | Como máximo una vez al día, para ver si hay una versión nueva. Puedes desactivarlo en los ajustes. La versión nueva solo se descarga cuando pulsas «Actualizar» | Una consulta de las últimas versiones |
| Microsoft WebView2 | Este componente de Windows dibuja las ventanas de los programas | Sus propias consultas a Microsoft |

**Estadísticas de jugadores (opcional).** Hasta que las activas en los ajustes, el programa no abre ningún puerto ni pide estadísticas a nadie. Una vez activadas, escucha en 127.0.0.1:18112 en este equipo y solo responde a la [extensión de navegador](https://github.com/Reoptima/vidinovi-statistics) aparte. Recibe los números públicos ya listos de los jugadores de tu batalla y nunca tu sesión.

<details>
<summary>Qué leen los programas en tu equipo</summary>

Vidinovi usa las repeticiones locales para localizar tus batallas y los modelos de tu instalación del juego para mostrarlas. El overlay obtiene los datos de vuelo y los sucesos de la batalla de la interfaz web local de War Thunder. También lee el registro y los ajustes del juego en tu equipo para saber el modo de la batalla, sus jugadores, qué pantalla del juego está abierta, tus resultados, tus teclas y si el propio juego oculta los apodos. Solo lee esos archivos. El overlay no captura la ventana del juego ni sigue el ratón en el juego. Al abrir la referencia, Vidinovi también guarda en el equipo los números de la versión actual del juego, hasta 3 MB. Los números de las versiones anteriores, desde la 2.61, vienen con el programa. Los ajustes se guardan en tu equipo.

</details>

<p align="center">
  <a href="https://github.com/Reoptima/vidinovi/issues/new/choose">Informar de un error</a>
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
