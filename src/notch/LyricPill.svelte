<script lang="ts">
  import { lyricLines, currentLine } from '../lib/lyrics';
  let text = $derived($lyricLines[$currentLine]?.text || '♪');
</script>

{#key text}
  <span class="lyric">{text}</span>
{/key}

<style>
  .lyric {
    display: block; max-width: 100%; padding: 0 14px; box-sizing: border-box;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    font-weight: 600; animation: in 0.25s ease both;
  }
  @keyframes in { from { opacity: 0; transform: translateY(4px); } to { opacity: 1; transform: none; } }
</style>
