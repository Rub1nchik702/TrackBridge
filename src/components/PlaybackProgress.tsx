import { useLayoutEffect, useRef, useState } from 'react';
import { formatMs, playbackPosition, type PlaybackAnchor } from '../lib/format';

interface PlaybackProgressProps {
  anchor: PlaybackAnchor;
  label: string;
}

export function PlaybackProgress({ anchor, label }: PlaybackProgressProps) {
  const fill = useRef<HTMLDivElement>(null);
  const [elapsedSeconds, setElapsedSeconds] = useState(
    () => Math.floor(playbackPosition(anchor, performance.now()) / 1000),
  );
  const duration = anchor.durationMs;
  const elapsedMs = Math.min(duration, elapsedSeconds * 1000);

  useLayoutEffect(() => {
    let frame = 0;
    let previousSeconds = -1;
    const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)');
    const draw = (now: number) => {
      const position = playbackPosition(anchor, now);
      const seconds = Math.floor(position / 1000);
      if (fill.current && (!reduceMotion.matches || seconds !== previousSeconds || position === duration)) {
        fill.current.style.transform = `scaleX(${duration > 0 ? position / duration : 0})`;
      }
      if (seconds !== previousSeconds) {
        previousSeconds = seconds;
        setElapsedSeconds(seconds);
      }
      if (anchor.playing && position < duration) frame = requestAnimationFrame(draw);
    };
    draw(performance.now());
    return () => cancelAnimationFrame(frame);
  }, [anchor, duration]);

  return (
    <div className="grid min-w-0 grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-2.5">
      <span className="tb-mono min-w-[5ch] text-right text-[11.5px] tabular-nums text-ink-muted">
        {formatMs(elapsedMs)}
      </span>
      <div
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={Math.max(1, duration)}
        aria-valuenow={elapsedMs}
        aria-valuetext={`${formatMs(elapsedMs)} / ${formatMs(duration)}`}
        className="h-1.5 overflow-hidden rounded-full bg-[var(--btn-bg-hover)]"
      >
        <div ref={fill} className="h-full w-full origin-left bg-accent" style={{ transform: 'scaleX(0)' }} />
      </div>
      <span className="tb-mono min-w-[5ch] text-[11.5px] tabular-nums text-ink-muted">
        {formatMs(duration)}
      </span>
    </div>
  );
}
