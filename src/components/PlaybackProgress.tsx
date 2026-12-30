import { useLayoutEffect, useRef, useState } from 'react';
import { formatMs, playbackPosition, type PlaybackAnchor } from '../lib/format';

interface PlaybackProgressProps {
  anchor: PlaybackAnchor;
  label: string;
}

function fillTransform(position: number, duration: number) {
  const fraction = duration > 0 ? position / duration : 0;
  return `translate3d(${(fraction - 1) * 100}%, 0, 0)`;
}

export function PlaybackProgress({ anchor, label }: PlaybackProgressProps) {
  const fill = useRef<HTMLDivElement>(null);
  const previousPosition = useRef<number | null>(null);
  const [elapsedSeconds, setElapsedSeconds] = useState(
    () => Math.floor(playbackPosition(anchor, performance.now()) / 1000),
  );
  const duration = anchor.durationMs;
  const elapsedMs = Math.min(duration, elapsedSeconds * 1000);

  useLayoutEffect(() => {
    const bar = fill.current;
    if (!bar) return;

    const position = playbackPosition(anchor, performance.now());
    const remaining = duration - position;
    const drift = (previousPosition.current ?? position) - position;
    previousPosition.current = null;
    bar.style.transform = fillTransform(position, duration);
    if (!anchor.playing || remaining <= 0) return;

    // Blend small Spotify timing corrections over two seconds. Seeks jump immediately.
    const blend = Math.min(2000, remaining);
    const correction = Math.abs(drift) <= Math.min(750, blend / 2) ? drift : 0;
    const frames: Keyframe[] = [
      { transform: fillTransform(position + correction, duration) },
    ];
    if (correction && blend < remaining) {
      frames.push({
        transform: fillTransform(position + blend, duration),
        offset: blend / remaining,
      });
    }
    frames.push({ transform: fillTransform(duration, duration) });
    const animation = bar.animate(frames, { duration: remaining, easing: 'linear', fill: 'both' });
    return () => {
      const elapsed = Number(animation.currentTime ?? 0);
      const residual = correction * Math.max(0, 1 - elapsed / blend);
      previousPosition.current = Math.min(duration, position + elapsed + residual);
      animation.cancel();
    };
  }, [anchor, duration]);

  useLayoutEffect(() => {
    // Only the text and accessible value need a React update each second.
    let timer: number | undefined;
    const updateTime = () => {
      const position = playbackPosition(anchor, performance.now());
      setElapsedSeconds(Math.floor(position / 1000));
      if (anchor.playing && position < duration) {
        timer = window.setTimeout(updateTime, Math.ceil(1000 - (position % 1000)));
      }
    };
    updateTime();
    return () => window.clearTimeout(timer);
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
        <div
          ref={fill}
          className="h-full w-full"
          style={{ background: 'linear-gradient(to right, var(--accent) calc(100% - 1.5px), transparent)' }}
        />
      </div>
      <span className="tb-mono min-w-[5ch] text-[11.5px] tabular-nums text-ink-muted">
        {formatMs(duration)}
      </span>
    </div>
  );
}
