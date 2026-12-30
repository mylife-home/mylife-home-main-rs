import { FunctionComponent } from 'react';
import { darken, styled } from '@mui/material/styles';

import { addLineBreaks } from '../lib/add-line-breaks';
import { LogItem, LogError } from '../../store/online-logs/types';
import { levels, findLevelByValue, getLevelStyle } from './levels';

const Root = styled('div')(({ theme }) => ({
  overflowY: 'auto',

  '& > span': {
    marginLeft: theme.spacing(2),
    fontFamily: 'monospace',
    fontSize: 12,
    display: 'inline',
    whiteSpace: 'pre-wrap',
    overflowWrap: 'break-word',
  },

  '& .secondary': {
    color: darken(theme.palette.background.paper, 0.5),
  },

  '& .stack': {
    color: theme.palette.error.main,
  },

  ...Object.fromEntries(levels.map((level) => [`& .level-${level.id}`, getLevelStyle(theme, level)])),
}));

const Console: FunctionComponent<{ data: LogItem[]; }> = ({ data }) => {
  return (
    <Root>
      {data.map(item => (
        <span key={item.id}>
          <Timestamp value={item.time} />
          <Space />
          <Level value={item.level} />
          <Space />
          <Location instanceName={item.instanceName} name={item.name} />
          <Space />
          <Message value={item.msg} />
          {item.err && (
            <>
              <Space />
              <Error value={item.err} />
            </>
          )}
          <LineEnd />
        </span>
      ))}
    </Root>
  );
};

export default Console;

const Timestamp: FunctionComponent<{ value: Date }> = ({ value }) => {
  return (
    <span className="secondary">
      {value.toLocaleString('fr-FR')}
    </span>
  );
};

const Level: FunctionComponent<{ value: number }> = ({ value }) => {
  const level = findLevelByValue(value);
  const levelDisplay = level ? level.id.toUpperCase() : `${value}`;

  return (
    <span className={level && `level-${level.id}`}>
      {levelDisplay}
    </span>
  );
};

const Location: FunctionComponent<{ instanceName: string; name: string; }> = ({ instanceName, name }) => {
  return (
    <span className="secondary">
      {`${name}@${instanceName}`}
    </span>
  );
};

const Message: FunctionComponent<{ value: string }> = ({ value }) => {
  return (
    <span>
      {value}
    </span>
  );
};

const Error: FunctionComponent<{ value: LogError }> = ({ value }) => {
  return (
    <span className="stack">
      {addLineBreaks(value.stack)}
    </span>
  );
};

const Space: FunctionComponent = () => {
  return (
    <span>
      {' '}
    </span>
  );
};

const LineEnd: FunctionComponent = () => {
  return (
    <span>
      {'\n'}
    </span>
  );
};
