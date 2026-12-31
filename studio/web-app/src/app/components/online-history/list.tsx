import { FunctionComponent, memo, MouseEvent } from 'react';
import { styled } from '@mui/material/styles';
import Button from '@mui/material/Button';
import Link from '@mui/material/Link';
import Table from '@mui/material/Table';
import TableBody from '@mui/material/TableBody';
import TableCell from '@mui/material/TableCell';
import TableContainer from '@mui/material/TableContainer';
import TableHead from '@mui/material/TableHead';
import TableRow from '@mui/material/TableRow';
import ArrowUpwardIcon from '@mui/icons-material/ArrowUpward';

import { humanizeDuration } from '../lib/durations';
import { isUnchanged } from '../../store/online-history/history';
import { ComponentHistoryItem, HistoryItem, StateHistoryItem } from '../../store/online-history/types';
import { getTypeLabel, TypeIcon } from './types';
import { ROW_HEIGHT, useScroll } from './use-scroll';

const Root = styled('div')({
  flex: 1,
  minHeight: 0,
  position: 'relative',
});

const Scroller = styled(TableContainer)(({ theme }) => ({
  height: '100%',
  overflowAnchor: 'none', // useScroll does it

  '& .MuiTable-root': {
    tableLayout: 'fixed',
  },

  '& .MuiTableCell-root': {
    height: ROW_HEIGHT,
    paddingTop: 0,
    paddingBottom: 0,
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },

  '& .spacer .MuiTableCell-root': {
    border: 0,
  },

  '& .type': { width: theme.spacing(14) },
  '& .time': { width: theme.spacing(33) },
  '& .instance': { width: '16%' },
  '& .component': { width: '18%' },
  '& .state': { width: '14%' },

  '& .MuiTableCell-root .MuiSvgIcon-root': {
    display: 'block',
    fontSize: 16,
  },

  '& .MuiLink-root': {
    maxWidth: '100%',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    fontSize: 'inherit',
  },

  '& .secondary': {
    color: theme.palette.text.secondary,
  },

  '& .new-value': {
    fontWeight: theme.typography.fontWeightMedium,
  },

  '& .arrival': {
    color: theme.palette.success.main,
  },

  '& .departure': {
    color: theme.palette.error.main,
  },
}));

const StartButton = styled(Button)(({ theme }) => ({
  position: 'absolute',
  top: `calc(${ROW_HEIGHT}px + ${theme.spacing(2)})`, // under the header
  left: '50%',
  transform: 'translateX(-50%)',
  borderRadius: theme.spacing(4),
  textTransform: 'none',
}));

/** A click shows the history of this instance or this component */
export type ListTarget = { instance: string } | { component: string };

interface ListProps {
  items: HistoryItem[]; // the newest first
  onSelect: (target: ListTarget) => void; // must be stable
}

const List: FunctionComponent<ListProps> = ({ items, onSelect }) => {
  const { scrollerRef, start, end, newCount, handleScroll, goToStart } = useScroll(items);

  return (
    <Root>
      <Scroller ref={scrollerRef} onScroll={handleScroll}>
        <Table stickyHeader>

          <colgroup>
            <col className="type" />
            <col className="time" />
            <col className="instance" />
            <col className="component" />
            <col className="state" />
            <col />
          </colgroup>

          <TableHead>
            <TableRow>
              <TableCell />
              <TableCell>{'Date/Heure'}</TableCell>
              <TableCell>{'Instance'}</TableCell>
              <TableCell>{'Composant'}</TableCell>
              <TableCell>{'État'}</TableCell>
              <TableCell>{'Valeur'}</TableCell>
            </TableRow>
          </TableHead>

          <TableBody>
            <Spacer rows={start} />
            {items.slice(start, end).map(item => (
              <Row key={item.id} item={item} onSelect={onSelect} />
            ))}
            <Spacer rows={items.length - end} />
          </TableBody>

        </Table>
      </Scroller>

      {newCount !== null && (
        <StartButton variant="contained" color="primary" startIcon={<ArrowUpwardIcon />} onClick={goToStart}>
          {newCount === 0 ? 'Revenir au début' : newCount === 1 ? '1 nouvelle ligne' : `${newCount} nouvelles lignes`}
        </StartButton>
      )}
    </Root>
  );
};

export default List;

/** Takes the place of the rows which are not drawn */
const Spacer: FunctionComponent<{ rows: number }> = ({ rows }) => rows > 0 && (
  <TableRow className="spacer">
    <TableCell colSpan={6} style={{ height: rows * ROW_HEIGHT }} />
  </TableRow>
);

const TIME_FORMAT: Intl.DateTimeFormatOptions = { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit', second: '2-digit' };
const timeFormat = new Intl.DateTimeFormat('fr-FR', TIME_FORMAT);
const fullTimeFormat = new Intl.DateTimeFormat('fr-FR', { ...TIME_FORMAT, year: 'numeric' });

const Row = memo<{ item: HistoryItem; onSelect: (target: ListTarget) => void }>(({ item, onSelect }) => (
  <TableRow hover>
    <TableCell title={getTypeLabel(item.type)}><TypeIcon type={item.type} /></TableCell>
    <TableCell className="secondary" title={fullTimeFormat.format(item.timestamp)}>{timeFormat.format(item.timestamp)}</TableCell>
    <TableCell><FilterLink text={item.instanceName} onClick={() => onSelect({ instance: item.instanceName })} /></TableCell>
    <TableCell>
      {'componentId' in item && <FilterLink text={item.componentId} onClick={() => onSelect({ component: item.componentId })} />}
    </TableCell>
    <Details item={item} />
  </TableRow>
));

const FilterLink: FunctionComponent<{ text: string; onClick: (e: MouseEvent) => void }> = ({ text, onClick }) => (
  <Link component="button" variant="body2" align="left" color="inherit" underline="hover" title={text} onClick={onClick}>{text}</Link>
);

const Details: FunctionComponent<{ item: HistoryItem }> = ({ item }) => {
  switch (item.type) {
    case 'instance-set':
      return <><TableCell className="arrival">{getTypeLabel(item.type)}</TableCell><TableCell /></>;
    case 'component-set':
      return <><TableCell className="arrival">{getTypeLabel(item.type)}</TableCell><ArrivalValues item={item} /></>;
    case 'instance-clear':
    case 'component-clear':
      return <><TableCell className="departure">{getTypeLabel(item.type)}</TableCell><TableCell /></>;
    case 'state-set':
      return <><TableCell title={item.stateName}>{item.stateName}</TableCell><StateChange item={item} /></>;
  }
};

const ArrivalValues: FunctionComponent<{ item: ComponentHistoryItem }> = ({ item: { values } }) => (
  <TableCell title={values.map(({ name, value }) => `${name} : ${JSON.stringify(value)}`).join('\n')}>
    {values.map(({ name, value }, index) => (
      <span key={name}>
        <span className="secondary">{index > 0 && ' · '}{name} </span>
        {JSON.stringify(value)}
      </span>
    ))}
  </TableCell>
);

const StateChange: FunctionComponent<{ item: StateHistoryItem }> = ({ item }) => {
  const { timestamp, value, previous } = item;
  const unchanged = isUnchanged(item);

  return (
    <TableCell>
      {previous && !unchanged && <span className="secondary">{JSON.stringify(previous.value)} → </span>}
      <span className={unchanged ? undefined : 'new-value'}>{JSON.stringify(value)}</span>
      {previous && (
        <span className="secondary">
          {unchanged
            ? ` · inchangée, reçue après ${humanizeDuration(timestamp - previous.receivedAt)}`
            : ` · après ${humanizeDuration(timestamp - previous.changedAt)}`}
        </span>
      )}
    </TableCell>
  );
};
