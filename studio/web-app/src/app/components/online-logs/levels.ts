import { CSSObject, Theme } from '@mui/material/styles';

// https://github.com/trentm/node-bunyan#levels
export interface Level {
  readonly id: string;
  readonly value: number;
  readonly description: string;
}

export const levels: readonly Level[] = [
  { id: 'fatal', value: 60, description: 'The service/app is going to stop or become unusable now. An operator should definitely look into this soon.' },
  { id: 'error', value: 50, description: 'Fatal for a particular request, but the service/app continues servicing other requests. An operator should look at this soon(ish).' },
  { id: 'warn', value: 40, description: 'A note on something that should probably be looked at by an operator eventually.' },
  { id: 'info', value: 30, description: 'Detail on regular operation.' },
  { id: 'debug', value: 20, description: 'Anything else, i.e. too verbose to be included in "info" level.' },
  { id: 'trace', value: 10, description: 'Logging from external libraries used by your app or very detailed application logging.' },
];

const levelsByValue = new Map(levels.map(level => [level.value, level]));

export const findLevelByValue = (value: number) => levelsByValue.get(value);

const LEVEL_COLORS: Record<string, string> = {
  error: '#cd3131', // red
  warn: '#bc05bc', // magenta
  info: '#0598bc', // cyan
  debug: '#949800', // yellow
  trace: '#555555', // white
};

export function getLevelColor(theme: Theme, level: Level) {
  return LEVEL_COLORS[level.id] ?? theme.palette.text.primary;
}

export function getLevelStyle(theme: Theme, level: Level): CSSObject {
  if (level.id === 'fatal') {
    // inverse
    return { color: theme.palette.background.default, background: theme.palette.text.primary };
  }

  return { color: getLevelColor(theme, level) };
}
