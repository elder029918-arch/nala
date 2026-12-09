# Voz costeña y mascota golden — diseño (aprobado 2026-12-09)

## Por qué
Elder habla español de la costa caribe colombiana y Nala le entiende mal. Además quiere una mascota
más viva: un perrito golden que reaccione a todo lo que hace Nala.

## Voz (aprobado: «Sí, adelante»)
No se entrena un modelo; se le enseña a Nala la forma de hablar del usuario.
1. **Pistas para Whisper**: campo `prompt` de la transcripción con frases costeñas, «Mis palabras»,
   las palabras corregidas y nombres de apps (≤ ~800 caracteres).
2. **Dialecto en el intérprete** (`voice/dialect.rs::canonical`): muletillas («ey», «eche», «porfa»,
   «pues»), formas con clítico («bájale», «súbele», «ábreme», «pásala», «quítala»), formas de usted
   («abra», «ponga», «busque»), «pa'» y alias mal oídos («wasap», «espotifai», «yutub»).
3. **Entrenar a Nala** (Ajustes → Voz): el usuario lee frases; Nala graba hasta el silencio,
   transcribe con Groq **sin ejecutar nada** y enseña lo oído. Solo si el usuario pulsa
   «Guardar corrección» se guarda el par «oído → quería decir» (el tramo que difiere). El audio
   nunca se guarda. Lista de correcciones y de «Mis palabras» editable (topes: 100 y 50).
   Las correcciones se aplican al texto de la voz del PC antes de interpretarlo.
4. **Acento latino**: sin internet se prefiere es-CO, es-US, es-MX, es-419 antes que es-ES;
   el 🎤 del móvil usa `es-CO`.

## Mascota (aprobado: opción B, cuerpo entero)
Golden retriever sentado con cola, collar rojo y placa. Reacciones nuevas además de las de hoy:
escucha (orejas arriba), piensa (ladea la cabeza), hecho (salto + cola), falló (orejas abajo),
música (mueve la cabeza al ritmo), archivo soltado (lo atrapa), respuesta del chat (cola),
tocarlo (corazones) y, en reposo visible, bostezo / rascarse / olfatear al azar.
Listening/thinking son actividad continua (no reacciones con tiempo); la música es fondo.

## Fuera de alcance
Entrenar un modelo acústico propio; voz hablada (TTS) de Nala.
