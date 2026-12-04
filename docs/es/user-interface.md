# Interfaz de usuario

La disposición del editor y los comandos y teclas del trabajo diario. Los usuarios nuevos empiezan por el [tutorial](tutorial.md).

El editor está dispuesto como EPLAN: una **cinta de opciones** con la pestaña Archivo
(Backstage: inicio, nuevo, abrir, guardar, importar, exportar, imprimir, ajustes) y las pestañas
*Inicio*, *Insertar*, *Edición*, *Ver*, *Dispositivos*, *Conexiones*, *Datos de
proyecto*, *Herramientas*, *Datos maestros*, *Plugins* y *Ayuda*, además de las pestañas
contextuales *Espacio de montaje* (diseño del armario) y *Cableado* (asistentes); una
**barra de acceso rápido** encima (guardar, lista de deshacer, cambio de página, espacio
de trabajo, búsqueda de comandos), que es la barra de título de la ventana principal en
Windows y Linux: arrastrarla mueve la ventana, un doble clic la maximiza, Minimizar,
Maximizar y Cerrar están en su extremo derecho y los bordes de la ventana cambian su
tamaño (*Ajustes › Apariencia › Usar la barra de título del sistema* devuelve a la
ventana la barra de título del sistema; la opción de línea de comandos
`--system-title-bar` inicia el editor con ella y activa el ajuste; con un controlador
gráfico de Intel hasta la build 20.19, como los de las HD Graphics 4400 y 4600, la ventana
la mantiene siempre, ya que estos controladores dibujan una ventana sin ella desplazada
respecto al puntero del ratón); **paneles** acoplables para la página, los
navegadores, el Centro de inserción, las propiedades, los mensajes y cada herramienta;
una **barra de estado** con posición, rejilla, capa, zoom, idioma, resultados de la
comprobación y los mensajes de la sesión.

| Acción | Cómo |
| --- | --- |
| Buscar cualquier comando | `Ctrl+Shift+P` / `F3` o el cuadro de búsqueda de la barra de acceso rápido: cada comando del editor y de los plugins por nombre, descripción emergente o lugar, y las entradas de los menús fijos (*Alinear: Izquierda*, *Nueva portada*, …); un comando de menú (*Alinear*, *Paneles*, *Tamaño de rejilla*, …) abre su menú en una ventana pequeña |
| Compartir un proyecto | *Archivo › Copiar enlace para compartir* copia una dirección del editor web que contiene todo el proyecto, comprimido después de `#project=`: quien la abra verá el proyecto en el navegador. No se sube nada, pues la parte después de `#` nunca sale del navegador; el editor de escritorio abre un enlace así pasado como argumento. Los proyectos pequeños caben en un chat o en un mensaje de foro; el aviso indica la longitud del enlace (comando `share_link`) |
| Teclas de acceso | `Alt` (o `F10`) muestra una letra bajo cada pestaña, una segunda letra (en la esquina de un botón) ejecuta un comando; `Esc` vuelve atrás |
| Colocar un símbolo | *Insertar › Centro de inserción* (`Ins`): búsqueda (`*` y `?` como comodines), favoritos, usados recientemente, símbolos, macros, dispositivos a partir de artículos, funciones no colocadas; clic y después clic en la página, o arrastrarlo a la página para colocarlo una vez y conservar la herramienta; `R` girar, `M` reflejar, `Esc` terminar |
| Dibujar hilos | `W` (*Insertar › Hilo*), clic en el inicio y en los puntos de esquina, termina automáticamente en un punto de conexión; `Space` invierte la esquina, `Enter` o un doble clic termina el hilo |
| Herramientas de dibujo | hilo, texto, gráficos, cotas y definiciones de conexión y de cable siguen activas para el elemento siguiente; `Esc` o un clic derecho termina la herramienta. La barra de estado muestra la indicación de la herramienta con las teclas actuales |
| Seleccionar / mover | clic, `Shift`+clic, arrastrar en el espacio vacío para la selección por ventana (de izquierda a derecha: los elementos que quedan dentro; de derecha a izquierda, discontinua: los elementos que toca), arrastrar los elementos para moverlos; mientras se arrastra en la edición del esquema o en el diseño del armario, el clic derecho gira 90° en sentido horario y `Shift`+clic derecho gira 90° en sentido antihorario. Las teclas de flecha mueven un paso de rejilla; clic derecho para los comandos de la selección. Las páginas liberadas, generadas y bloqueadas se pueden seleccionar y copiar, no cambiar |
| Editar propiedades | panel *Propiedades* con las pestañas *Dispositivo*, *Presentación*, *Artículos*, *Propiedades*, *Conexiones*; `F2` o un doble clic resalta el panel, o muestra las propiedades en una ventana junto al puntero cuando el panel está oculto; varios símbolos: sus campos comunes. *Pertenece al dispositivo* mueve la función a otro dispositivo cuando se pulsa `Enter` o se abandona el campo (`Esc` restaura); *Renombrar dispositivo* renombra el dispositivo entero |
| Estructura de la página | *Inicio › Propiedades de la página* (o clic derecho sobre una página): función (`=`) y lugar (`+`), y el tipo de documento (`&`) en cuanto la gestión de identificadores de estructura lo usa; *Inicio › Ordenar páginas por designación* ordena las páginas según ella |
| Recuadro de estructura | *Insertar › Recuadro de estructura*: clic en dos esquinas, después fije la función (`=`) y / o el lugar (`+`) de la zona en el panel *Propiedades* (vacío = heredado), la esquina de los identificadores, el desplazamiento del texto y el contorno; tome el recuadro por su contorno para moverlo |
| Cambios sin guardar | un proyecto nuevo o abierto (también desde la lista de recientes, una plantilla, la base de datos de proyectos, el almacén o el servidor de proyectos) y el cierre de la ventana preguntan primero: *Guardar* guarda y después continúa, *Descartar los cambios*, *Cancelar*; los cambios sin guardar siguen sin guardar (`*`) cuando la aplicación se inicia de nuevo |
| Eliminar página | *Inicio › Eliminar página* (o clic derecho sobre una página) pregunta primero cuando la página no está vacía; las páginas liberadas y las bloqueadas por otro usuario no se pueden eliminar; deshacer recupera una página |
| Pestañas de página | las páginas abiertas últimamente son pestañas situadas sobre la página (los nombres largos terminan en `…`, el nombre completo y la descripción al pasar el puntero); `Ctrl+Tab` / `Ctrl+Shift+Tab` cambian, `Ctrl+W`, la cruz de la pestaña actual o un clic central cierra una pestaña |
| Cables | *Conexiones › Cables*; seleccionar hilos › *Asignar al cable*; un solo hilo: cable y conductor |
| Números de hilo | *Conexiones › Numeración de hilos…*; un solo hilo: escribir un número (la numeración automática lo conserva) |
| Macros | seleccionar elementos, clic derecho › *Guardar selección como macro…*; colocarlas desde el Centro de inserción o con *Insertar › Macro…* |
| Configurador | *Datos de proyecto › Configurador*: opciones, reglas con macros de página, *Generar páginas* |
| Cambios en bloque | *Datos de proyecto › Editar en tabla* (o el botón de tabla de un navegador): dispositivos, conexiones, bornes, cables, pines de conector, puntos de PLC, páginas, artículos y los resultados de la inspección; filtrar, editar, rellenar, buscar y reemplazar, CSV |
| Comprobación del proyecto | panel *Mensajes* (`F4`): tabla ordenable de los mensajes; un clic muestra el objeto, un clic derecho acepta, cambia el nivel o desactiva la comprobación |
| Climatización del armario | diseño del armario: seleccionar el armario › *Climatización (IEC 60890)* |
| Regletas de bornes / PLC | *Dispositivos › Regletas de bornes* / *Dispositivos › Resumen PLC* |
| Conectores | colocar pines del grupo de símbolos *Conectores*; *Dispositivos › Conectores* para el orden de los pines y ambos lados |
| Revisiones | *Datos de proyecto › Revisiones*: crear (y liberar) revisiones, flujo de aprobación, bloquear / desbloquear páginas, ver los cambios |
| Comparar | *Datos de proyecto › Comparar y líneas base*: crear líneas base, comparar, aplicar diferencias |
| Comentarios | espacio de trabajo o navegador *Comentarios*, *Insertar › Comentario* e *Insertar › Marcado* (redline / greenline) |
| Ajustes | *Archivo › Ajustes*: ajustes del proyecto (numeración de hilos, referencias cruzadas, comprobaciones, marcado, esquema de ajustes) y ajustes de usuario (apariencia, escala de la interfaz, idioma, vista 3D dibujada por la tarjeta gráfica, opacidad de las paredes, ángulo de apertura de la puerta, dirección de giro y fila de botones de la vista 3D, tiempo de fotograma y fotogramas por segundo en la barra de título, qué se abre al iniciar, teclas y gestos, cinta de opciones, servidores) en un solo diálogo; *Apariencia › Cruz filar del esquema* prolonga la cruz filar de colocación hasta los bordes del lienzo |
| Esquema de ajustes | *Datos de proyecto › Exportar ajustes… / Importar ajustes…*: la numeración de hilos, los potenciales, los valores predeterminados y los colores de los hilos, el marcado, los valores predeterminados de las mangueras, las referencias cruzadas, el esquema de comprobación y las capas del proyecto como un solo archivo para otros proyectos (herramientas `export_settings`, `import_settings`); el panel Capas exporta e importa las capas solas |
| Paneles | arrastre la pestaña de cualquier panel (página, navegadores, Centro de inserción, propiedades, mensajes, herramientas) al lado, encima o debajo de otro o entre sus pestañas; las herramientas (informes, cables, revisiones, artículos, …) se abren como ventanas flotantes, *Acoplar* en una ventana la pone en el espacio de trabajo y el menú del panel (`⋯`) vuelve a hacer flotante un panel acoplado, lo pone junto a sus pestañas (*Dividir a la derecha*, *Dividir hacia abajo*) o lo cierra (la elección se recuerda); la página no se puede cerrar (un clic en una página la recupera), los navegadores no tienen cruz en su pestaña; una barra de pestañas demasiado estrecha para sus títulos muestra iconos y una lista de todas sus pestañas (la flecha junto al menú del panel); *Ver › Paneles* muestra u oculta cada uno, por zonas, y *Restablecer la disposición de los paneles* devuelve a su sitio los paneles del espacio de trabajo actual; los paneles flotantes y las elecciones de acoplamiento pertenecen a su espacio de trabajo; `F6` pasa de un panel a otro |
| Varios monitores | menú del panel (`⋯`) › *Abrir en una ventana nueva* muestra un panel en una ventana propia, para moverla a otro monitor, maximizarla o mostrarla a pantalla completa (`F11`, *Ver › Pantalla completa*); *Mover a la ventana* y *Volver a la ventana principal* lo siguen moviendo, sus pestañas se dividen y se arrastran como en la ventana principal; *Ver › Vista 3D en una ventana nueva* lo hace con la vista 3D del diseño del armario, *Página junto a la vista 3D* muestra ambas una al lado de la otra en un solo monitor; la página se queda en la ventana principal con la cinta, las teclas de los comandos funcionan en cada ventana y *Mostrar en la vista 3D* va a la vista 3D donde esté; cerrar una ventana devuelve sus paneles a la ventana principal; las ventanas pertenecen a su espacio de trabajo y se abren donde estaban (también en los espacios de trabajo guardados y al volver a iniciar: en el mismo monitor, con su tamaño, maximizadas o a pantalla completa, también en monitores con otra escala), *Ver › Reunir las ventanas* las recupera tras desconectar un monitor; en el navegador son ventanas dentro de la página |
| Selección cruzada | *Ver › Modo de selección cruzada* (`Ctrl+Shift+X`) mantiene iguales las selecciones del esquema, del diseño del armario y de su vista 3D, en ambos sentidos y en cada ventana: un dispositivo, un borne, un hilo o un cable seleccionado en la página se selecciona en el diseño, uno elegido en el diseño o en la vista 3D se selecciona en la página (la página mostrada si está allí, si no la página de su función principal); *Mostrar en la vista 3D* (`Ctrl+Shift+D`) y *Mostrar en el diseño del armario* llevan de la página al diseño, *Mostrar en el esquema* (`Ctrl+Shift+E`, *Espacio de montaje › Ver* y el menú del clic derecho del diseño) vuelve; Ctrl + clic o un doble clic en una referencia cruzada de una bobina o de un contacto selecciona el contacto o la bobina en la página que nombra; *Ajustes › Teclas y gestos › Ratón*: un doble clic en un dispositivo, un cable o un hilo abre sus propiedades o lo muestra en la otra vista; lo que una vista borra ya no queda seleccionado en las demás; *Eliminar por completo* (`Ctrl+Delete`, *Inicio › Edición* y los menús contextuales del diseño y de la vista 3D) elimina los dispositivos seleccionados de todo el proyecto: sus funciones en todas las páginas, sus posiciones en el diseño y sus datos de dispositivo (un borne seleccionado solo) |
| Espacios de trabajo | *Ver › Espacios de trabajo* o el selector de la barra de acceso rápido: *Esquema*, *Diseño del armario*, *Cableado*, *Montaje*, *Comentarios*, *Preplanificación*, *Simulación*, cada uno con su propia disposición de los paneles; *Guardar espacio de trabajo…* conserva la disposición y la cinta bajo un nombre (lo guarda la aplicación) |
| Cinta de opciones | los grupos que no caben en la ventana se contraen desde la derecha en un botón con sus comandos; un doble clic en una pestaña o la flecha de la derecha la minimiza; *Archivo › Ajustes › Cinta de opciones* oculta grupos, añade grupos propios de comandos y los exporta / importa |
| Teclas y gestos | *Archivo › Ajustes › Teclas y gestos*, cuatro secciones. *Atajos de teclado*: grabar, borrar o restablecer las teclas de cada comando (también Delete y las teclas de flecha de la página, las teclas que mueven por la vista 3D); agrupados por pestaña de la cinta, un filtro busca en todos los grupos; los conflictos se muestran donde ambas teclas actúan (la página, el diseño del armario), las teclas las guarda la aplicación y se muestran en las descripciones emergentes, las indicaciones y la ayuda; `Esc` y las teclas del portapapeles quedan fijas. *Teclas modificadoras*: Shift, Ctrl, Alt o desactivado para añadir a la selección, abrir el enlace de un texto, tomar un solo elemento de un conjunto, invertir *Mantener conexiones* para un movimiento, girar hacia atrás al mover, moverse más rápido en 3D, desplazarse lateralmente y hacer zoom al desplazarse. *Ratón*: grabar o añadir el botón (con un modificador) que desplaza las vistas planas, orbita y desplaza la vista 3D, cancela un dibujo, gira al mover, y los dobles clics que terminan un dibujo, abren la selección y giran la vista 3D; el botón izquierdo solo sigue siendo el que selecciona y dibuja. *Rueda y táctil*: qué hace el desplazamiento y su dirección, qué hacen dos dedos (desplazar y hacer zoom a la vez, solo zoom, solo desplazar; en pantallas táctiles y paneles táctiles) y tres dedos en una pantalla táctil (como dos, o cualquiera de ellos). Los conflictos se muestran en cada sección, cada una tiene su restablecimiento |
| Solicitudes de cambio | *Datos de proyecto › Solicitudes de cambio*: solicitudes, importación y exportación CSV / JSON |
| Exportación | *Archivo › Exportación*: PDF, DXF / DWG (página / todas), SVG, HTML, lista de hilos para producción, diseño del armario en 3D (glTF / STEP / IGES / IFC / JT / Parasolid / SolidCraft) |
| Importar dibujos antiguos | *Archivo › Importación › Importar DXF / DWG como página…* |
| Símbolos propios | *Datos maestros › Editor de símbolos*; aparecen bajo *Símbolos de usuario* en el Centro de inserción |
| Cajetines / formularios de informe | *Datos maestros › Formularios y marcos*; por página en las propiedades de la página |
| Producción del armario | pestaña *Espacio de montaje*: *Pletina*, *Recorte*, *Datos CN* (DXF / DWG / CSV) |
| Dispositivos de puerta | *Espacio de montaje › Puerta (frente)* para los dispositivos de puerta y los recortes, *Puerta (interior)* (reflejada) para las canaletas y el cableado de la puerta; 3D: *Puerta abierta* en la fila de botones de la parte superior de la vista 3D y en *Espacio de montaje › Mostrar*, el ángulo de apertura en el menú del clic derecho (90 … 180°, guardado como los demás ajustes de usuario); la fila de botones cambia los ajustes de *Espacio de montaje › Mostrar* (hilos, canaletas abiertas, paredes delante, …), *Ajustes › Apariencia › Botones de vista* la oculta |
| Cablear el armario | espacio de trabajo *Cableado*: elegir un hilo en la lista o en 3D, *Cableado* / *Problema*, la flecha a la derecha del hilo actual oculta sus detalles para ampliar la vista 3D; *Cableado › Modo tableta* para pantallas táctiles; `--wiring` (web: `#wiring`) inicia en el espacio de trabajo Cableado con el modo tableta para esa sesión, `#wiring&server=/projects&open=<proyecto>` con ese proyecto del servidor de proyectos ([servidor de proyectos](project-server.md)) |
| Textos del proyecto en varios idiomas | *Datos de proyecto › Idiomas del proyecto*: idiomas de destino, *Recopilar los textos del proyecto*, traducir (o CSV para traductores); *Datos de proyecto › Exportar como PDF en idioma* |
| Informe de inspección y ensayo | *Herramientas › Informe de inspección y ensayo* (IEC 60364-6 / DIN VDE 0100-600, sin servidor de proyectos): los datos del informe, los valores en el origen y la inspección visual con puntos propios, los límites, *Firmar el informe*, una sección por fuente SELV / PELV y por circuito (rellenada a partir del esquema, *falta* marcado, *Mostrar en el esquema*); los valores se aplican cuando se abandona un campo; *Exportar Excel*; la página web del servidor de proyectos muestra el mismo informe en una tableta |
| Mangueras / lazos PCT | dibujar hilos entre conexiones de fluidos / P&ID; propiedades y configuración de la manguera en las propiedades del hilo; *Herramientas › Fluidos y proceso* (mangueras, grupos de dispositivos, vínculos electrofluídicos y *Sincronizar*, lazos PCT) |
| Mazos | *Conexiones › Mazos*; seleccionar los hilos entre dos dispositivos › *Asignar al mazo*, o por conexión en las propiedades del hilo; topología 3D, protecciones, fijaciones, tratamiento de los extremos, KBL, interfaz de mazos y exportación 3D en el panel |
| Ayuda | `F1` abre el capítulo del tutorial del panel en uso; el panel Ayuda tiene la guía rápida (la primera hora, con enlaces al tutorial), el tutorial y los atajos de teclado; *Ayuda › Tutorial*, *Ayuda › Página de inicio* (*Archivo › Inicio* con los 13 capítulos), *Ayuda › Acerca de OpenECraft*, *Ayuda › Historial de versiones* (una página por versión, agrupadas por serie; al primer inicio de una versión nueva, *Novedades de OpenECraft* muestra sus cambios), *Ayuda › Aviso legal y privacidad* (la exención de responsabilidad, el aviso de privacidad y, en un editor web alojado, el aviso legal de su operador) |
| Diálogos | se abren centrados sobre el editor y conservan el lugar y el tamaño que se les dio; `Esc` cierra el que está encima, *Cancelar* descarta lo escrito; la búsqueda de comandos se cierra con un clic fuera |
| Desplazar / zoom | arrastrar con el botón derecho o central del ratón / rueda del ratón (la rueda horizontal y `Shift`+rueda desplazan lateralmente; botones y modificadores en *Ajustes › Teclas y gestos*), `F` ajusta la página; *Ver › Zoom*: ajustar página, zoom 100 %, acercar, alejar |
| Panel táctil / pantalla táctil | en cada vista 2D y 3D: pellizcar hace zoom, dos dedos desplazan (también junto con el pellizco); en una pantalla táctil un dedo funciona como el botón izquierdo del ratón. *Ajustes › Teclas y gestos › Rueda y táctil*: desplazamiento *Automático* (los paneles táctiles identificados desplazan, las ruedas de ratón identificadas hacen zoom); *Origen del desplazamiento*: *Suponer panel táctil de Windows* (predeterminado) trata el desplazamiento desconocido por puntos o por fracciones de línea como entrada de panel táctil, mientras que el desplazamiento por líneas enteras y por páginas hace zoom; *Estricto* trata cada origen desconocido como una rueda de ratón; *Hace zoom (rueda del ratón)* o *Desplaza (panel táctil)*, la dirección del desplazamiento por la rueda invertida, dos dedos ajustados a solo zoom o solo desplazar, tres dedos a su propia elección |
| Moverse en 3D | arrastrar: orbitar; botón derecho / central o Shift+arrastrar: desplazar; rueda: zoom en el puntero (hasta dentro de una sala); doble clic: mirar a lo que se pulsó; `W` `A` `S` `D` / teclas de flecha, `Q` `E`: moverse (Shift: más rápido); barra de la vista: frente, izquierda, derecha, atrás, arriba, isométrica, *Ajustar* (`Home`) |
| Páginas | `Page Up` / `Page Down`, navegador *Páginas* (su menú contextual también añade una página de esquema después de la página, renumera y elimina páginas), cambio de página de la barra de acceso rápido |
| Deshacer / rehacer | `Ctrl+Z` / `Ctrl+Y`; la lista de deshacer de la barra de acceso rápido deshace varios pasos |
| Copiar / pegar | `Ctrl+C` / `Ctrl+X` / `Ctrl+V`, *Inicio › Cortar* / *Copiar* / *Pegar* |

## Conductores curvos en la hoja

En el modo de selección, arrastre un conductor con Ctrl para curvarlo entre sus extremos fijos. Arrastre el tirador central de la curva seleccionada para cambiar su forma en la cuadrícula. Para moverla, arrastre por otra parte del conductor. Para enderezarla, lleve el tirador a la recta entre los extremos. La tecla se puede configurar en los gestos del ratón. La impresión y la exportación conservan la curva.

## Asistente de IA

*Plugins › Asistente de IA* (Ctrl+Alt+I) abre junto a la página un chat con un modelo de
IA de su elección. En *Ajustes › Asistente de IA* conecta servicios con su propia clave:
Anthropic (Claude), OpenAI, Google Gemini, Mistral, OpenRouter, un modelo en este equipo
(Ollama, LM Studio) o cualquier otro servicio con la interfaz de OpenAI; *Cargar modelos*
lista sus modelos. Las claves se guardan en el almacén de credenciales de Windows, en
otros sistemas hasta que se cierra el editor; nunca en los ajustes ni en el proyecto.

Con una suscripción de Claude, ChatGPT o Gemini, añada su programa de agente en lugar de
una clave (solo escritorio): *Suscripción de Claude (Claude Code)*, *Suscripción de
ChatGPT (Codex)* o *Suscripción de Gemini (Gemini CLI)*. Instale el programa e inicie
sesión una vez en un terminal (`claude` y luego `/login`, `codex login`, `gemini`);
*Probar el programa* muestra la versión encontrada. El programa ejecuta cada solicitud con su
propio modelo y los límites de la suscripción; el editor nunca ve la cuenta. Solo accede
al proyecto abierto mediante las herramientas del editor (un punto de acceso MCP propio
en este equipo), sus cambios le esperan como los del asistente y sus propias
herramientas (archivos, comandos) están desactivadas o son de solo lectura. Un chat
continúa la sesión del programa.

- *Preguntar* responde a partir del proyecto y no cambia nada; *Agente* puede cambiarlo.
  El asistente usa los comandos de los plugins, la comprobación del proyecto, los
  informes y las exportaciones: las herramientas del servidor MCP.
- Un cambio le espera: *Permitir*, *Permitir en este chat*, *Permitir siempre* u
  *Omitir*. Lo que solo lee se ejecuta enseguida.
- Cada solicitud es un paso de deshacer; *Restaurar* en una solicitud vuelve al estado
  anterior, con el proyecto y el chat.
- Los botones sobre la entrada eligen lo que acompaña a una solicitud: la página
  mostrada, la selección y los mensajes de la comprobación. `#` nombra una página o un
  equipo, `/` inicia una instrucción de los plugins
  (`/draw_circuit un arrancador de motor con relé de sobrecarga`).
- Los chats se guardan por proyecto (*Chats*). *Preguntar al asistente de IA* en el menú
  de un mensaje de la comprobación y de la selección en la página se los pasa al
  asistente.
- Los agentes de este equipo (Claude Code, VS Code, Cursor, Claude Desktop) pueden usar el
  proyecto abierto mediante el punto de acceso MCP del editor, configurado en la misma
  página de ajustes.
