# ovia-inc-acoustic-exposure-check

Una autoprueba defensiva que mide qué parte de una grabación de
tecleo podría recuperar una persona que la escuche. La herramienta
recibe dos archivos WAV, una grabación de registro y una grabación de
prueba, hechas por la misma persona en el mismo teclado, e informa
cuántas pulsaciones de la grabación de prueba coinciden con teclas
registradas con confianza, cuántas quedan desconocidas y qué cambiar
para que la próxima grabación revele menos.

Creado por Ovia Inc.

## Alcance defensivo

La herramienta mide grabaciones que una persona hizo de su propio
tecleo, en su propio teclado, para su propia conciencia del riesgo.
La herramienta funciona sin conexión sobre archivos de audio que
entrega la persona usuaria. La herramienta no tiene modo de micrófono
en vivo, ni captura en segundo plano, ni funciones de vigilancia, por
diseño. Contexto de investigación: desde 2023, clasificadores de
aprendizaje profundo recuperan pulsaciones de portátiles desde
grabaciones de teléfono y de llamadas con alta precisión, así que la
defensa honesta empieza por conocer el nivel de exposición de cada
instalación.

## Por qué una malla de Rust y Python

Línea de reutilización: Rust cubre la captura y la extracción de
características porque la carta asigna a Rust el binario único y
autónomo, la velocidad y el verificador más estricto en tiempo de
compilación. Python cubre el clasificador y el informe porque la
carta asigna a Python los modelos y la orquestación. La malla
reutiliza el patrón de los verificadores de seguridad de OVIA:
registrar, medir, veredicto, mitigación. El tipado estricto de Rust
atrapa clases enteras de errores antes de que el binario se ejecute,
y el lado de Python se mantiene lo bastante pequeño para leerse de
una sola mirada.

## Cómo funciona la prueba

1. Registro. La persona usuaria graba un WAV corto mientras teclea
   una secuencia de teclas conocida en el teclado bajo prueba, y
   entrega esa secuencia junto con la grabación. El binario de Rust
   segmenta los eventos de pulsación por energía de trama y extrae
   características espectrales por evento: frecuencia dominante,
   centroide espectral, tasa de cruces por cero, duración y energía.
   El lado de Python promedia los eventos registrados en un perfil
   por tecla.
2. Prueba. La persona usuaria graba un segundo WAV de tecleo en el
   mismo teclado. El binario de Rust extrae las mismas
   características por pulsación.
3. Correspondencia. Cada pulsación de prueba se compara con todos
   los perfiles registrados en el espacio logarítmico de frecuencias.
   Una pulsación cuenta como recuperada cuando el perfil más cercano
   queda dentro de la tolerancia y con ventaja clara sobre el
   segundo. Todo lo demás queda desconocido.
4. Informe. El informe indica el total de pulsaciones, el total
   recuperado con confianza, el total desconocido, el texto
   recuperado con un ? donde una pulsación quedó desconocida, una
   calificación de exposición y las mitigaciones estándar.

## Compilación y ejecución

```sh
cargo build --release
python3 python/make_fixtures.py /tmp/fixtures
KEYS=$(python3 -c "import json;print(''.join(json.load(open('/tmp/fixtures/ground_truth.json'))['enrol_keys']))")
python3 python/exposure_check.py \
  --enrol /tmp/fixtures/enrol.wav \
  --enrol-keys "$KEYS" \
  --test /tmp/fixtures/test.wav \
  --out /tmp/fixtures/report.json
```

El generador de datos de prueba sintetiza clics de tecleo con una
frecuencia distinta por tecla, así que toda la cadena funciona y se
prueba sin grabaciones reales. En uso real, los dos archivos
sintéticos se sustituyen por dos grabaciones del tecleo de la
persona usuaria en el teclado bajo prueba, con la secuencia de
registro tecleada en el mismo orden que la grabación.

El binario de Rust también funciona por su cuenta:

```sh
target/release/acoustic-exposure-check features grabacion.wav
```

## Calificación de exposición

- Pass: poco se pudo recuperar en estas condiciones. Conviene
  mantener los hábitos que produjeron ese resultado.
- Fix: una parte significativa de las pulsaciones volvió. Aplicar
  las mitigaciones y medir de nuevo.
- Kill: la grabación entrega el tecleo. El hábito tiene que cambiar
  antes de la próxima llamada o grabación sensible.

## Mitigaciones que lleva el informe

- Usar un gestor de contraseñas con autocompletado, o claves de
  acceso, para no teclear secretos al alcance de un micrófono.
- Silenciar el micrófono al teclear credenciales en llamadas y en
  reuniones grabadas.
- Tratar las grabaciones de escritorio y las pantallas compartidas
  como material sensible: un tecleo audible en una grabación es un
  tecleo que una persona oyente puede estudiar.
- Preferir teclados más silenciosos y mantener teléfonos y
  grabadoras lejos del teclado durante el trabajo sensible.

## Pruebas

```sh
cargo test --release
python3 -m unittest discover -s python/tests -v
```

Las pruebas de Rust cubren la segmentación, la precisión de la
frecuencia dominante, el manejo del silencio y la ida y vuelta de
WAV con señales sintetizadas. Las pruebas de Python construyen
datos sintéticos y cubren los conteos de segmentación de extremo a
extremo, la precisión de correspondencia en teclas registradas, el
camino desconocido para una tecla no registrada y la forma y la
calificación del informe.

## Límites de la v0

- Las características son resúmenes espectrales simples, no un
  clasificador neuronal entrenado. Los teclados reales varían según
  la posición de la tecla, la fuerza de tecleo y la acústica del
  espacio, así que la recuperación real diferirá de los datos
  sintéticos, por lo general a la baja.
- Las grabaciones de registro y de prueba deben venir del mismo
  teclado en condiciones parecidas. Un perfil registrado en un
  teclado dice poco sobre otro.
- Solo entrada WAV, PCM de 16 bits, mono o estéreo.
- La calificación orienta a la persona que hizo las grabaciones, sin
  certificar instalación alguna.

## Estructura

- `src/` extractor de características en Rust, un solo binario, sin
  dependencias.
- `python/exposure_check.py` clasificador, correspondencia e informe.
- `python/make_fixtures.py` generador de datos de prueba sintéticos.
- `python/tests/` pruebas de la cadena completa.

English : [README.md](README.md). Français : [README.fr.md](README.fr.md).
