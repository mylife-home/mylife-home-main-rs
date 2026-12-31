import { FunctionComponent, useMemo, useState } from 'react';

import { styled } from '@mui/material/styles';
import Table from '@mui/material/Table';
import TableBody from '@mui/material/TableBody';
import TableCell from '@mui/material/TableCell';
import TableSortLabel from '@mui/material/TableSortLabel';
import TableContainer from '@mui/material/TableContainer';
import TableHead from '@mui/material/TableHead';
import TableRow from '@mui/material/TableRow';
import Tooltip from '@mui/material/Tooltip';
import CheckCircleIcon from '@mui/icons-material/CheckCircle';

import { addLineBreaks } from '../lib/add-line-breaks';
import { NamedInstanceInfo } from '../../store/online-instances-view/types';
import Hardware from './hardware';
import Uptime from './uptime';
import Wifi from './wifi';
import Actions from './actions';
import { compareText, formatVersion, sortVersionNames } from './versions';

const Root = styled(TableContainer)(({ theme }) => ({
  flex: 1,
  minHeight: 0,

  '& .MuiTableCell-root': {
    height: theme.spacing(7),
    paddingTop: 0,
    paddingBottom: 0,
    whiteSpace: 'nowrap',
  },

  '& .secondary': {
    color: theme.palette.text.secondary,
  },

  '& .long-text': {
    maxWidth: theme.spacing(85),
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },

  '& .followed-version': {
    display: 'flex',
    alignItems: 'center',
    gap: theme.spacing(1),
    fontWeight: theme.typography.fontWeightMedium,

    '&.up-to-date': {
      color: theme.palette.success.dark,
    },

    '&.late': {
      color: theme.palette.warning.dark,
    },
  },

  '& .offline .MuiTableCell-root': {
    '&, & *': {
      color: theme.palette.text.disabled,
    },

    '& .offline-since': {
      color: theme.palette.error.main,
    },
  },
}));

export interface FollowedVersion {
  name: string;
  newest: string | null; // null if 'up to date' has no meaning
}

type SortColumn = 'instanceName' | 'followedVersion' | 'hardware' | 'instanceUptime';

interface Sort {
  column: SortColumn;
  direction: 'asc' | 'desc';
}

interface ListProps {
  data: NamedInstanceInfo[];
  followedVersion: FollowedVersion | null;
}

const List: FunctionComponent<ListProps> = ({ data, followedVersion }) => {
  // The oldest versions first: what remains to update
  const [sort, setSort] = useState<Sort>({ column: followedVersion ? 'followedVersion' : 'instanceName', direction: 'asc' });
  const sortedData = useSortedData(data, sort, followedVersion);

  return (
    <Root>
      <Table stickyHeader>

        <TableHead>
          <TableRow>
            <TableHeader sort={sort} setSort={setSort} column='instanceName' title='Instance' />
            <TableHeader sort={sort} setSort={setSort} column='hardware' title='Matériel' />
            <TableHeader sort={sort} setSort={setSort} column='instanceUptime' title='Démarrée depuis' />
            <TableCell>{'Wifi'}</TableCell>
            {followedVersion && (
              <TableHeader sort={sort} setSort={setSort} column='followedVersion' title={followedVersion.name} />
            )}
            <TableCell>{followedVersion ? 'Autres versions' : 'Versions'}</TableCell>
            <TableCell>{'Fonctionnalités'}</TableCell>
            <TableCell>{'Actions'}</TableCell>
          </TableRow>
        </TableHead>

        <TableBody>
          {sortedData.map(instance => (
            <TableRow key={instance.instanceName} hover className={instance.offlineSince === null ? undefined : 'offline'}>
              <TableCell>
                <Tooltip title={addLineBreaks([`Type : ${instance.type}`, `Nom d'hôte : ${instance.hostname}`])}>
                  <span>{instance.instanceName}</span>
                </Tooltip>
              </TableCell>
              <TableCell><Hardware value={instance.hardware} /></TableCell>
              <TableCell><Uptime instance={instance} /></TableCell>
              <TableCell><Wifi instance={instance} /></TableCell>
              {followedVersion && (
                <TableCell><Version value={instance.versions[followedVersion.name]} followedVersion={followedVersion} /></TableCell>
              )}
              <TableCell className='long-text'><Versions versions={instance.versions} excluded={followedVersion?.name} /></TableCell>
              <TableCell className='long-text secondary'><Capabilities value={instance.capabilities} /></TableCell>
              <TableCell><Actions instance={instance} /></TableCell>
            </TableRow>
          ))}
        </TableBody>

      </Table>
    </Root>
  );
};

export default List;

interface TableHeaderProps {
  column: SortColumn;
  title: string;
  sort: Sort;
  setSort: (newSort: Sort) => void;
}

const TableHeader: FunctionComponent<TableHeaderProps> = ({ column, title, sort, setSort }) => {
  const onClick = () => {
    const isAsc = sort.column === column && sort.direction === 'asc';
    setSort({ column, direction: isAsc ? 'desc' : 'asc' });
  };

  return (
    <TableCell sortDirection={sort.column === column ? sort.direction : false}>
      <TableSortLabel active={sort.column === column} direction={sort.column === column ? sort.direction : undefined} onClick={onClick}>
        {title}
      </TableSortLabel>
    </TableCell>
  );
};

const Version: FunctionComponent<{ value: string; followedVersion: FollowedVersion }> = ({ value, followedVersion: { name, newest } }) => {
  const upToDate = value === newest;
  const status = newest === null ? '' : upToDate ? 'up-to-date' : 'late';

  return (
    <span className={`followed-version ${status}`}>
      {formatVersion(name, value)}
      {upToDate && <CheckCircleIcon sx={{ fontSize: 14 }} />}
    </span>
  );
};

const Versions: FunctionComponent<{ versions: NamedInstanceInfo['versions']; excluded?: string }> = ({ versions, excluded }) => {
  const items = sortVersionNames(Object.keys(versions))
    .filter(name => name !== excluded)
    .map(name => ({ name, value: formatVersion(name, versions[name]) }));

  return (
    <Tooltip title={addLineBreaks(items.map(({ name, value }) => `${name} : ${value}`))}>
      <span>
        {items.map(({ name, value }, index) => (
          <span key={name}>
            <span className='secondary'>{index > 0 && ' · '}{name} </span>
            {value}
          </span>
        ))}
      </span>
    </Tooltip>
  );
};

const Capabilities: FunctionComponent<{ value: string[] }> = ({ value }) => {
  const items = [...value].sort(compareText);

  return (
    <Tooltip title={addLineBreaks(items)}>
      <span>{items.join(', ')}</span>
    </Tooltip>
  );
};

function useSortedData(data: NamedInstanceInfo[], sort: Sort, followedVersion: FollowedVersion | null) {
  return useMemo(() => {
    const comparator = getComparator(sort.column, followedVersion);
    const direction = sort.direction === 'asc' ? 1 : -1;
    return [...data].sort((a, b) => direction * comparator(a, b) || compareText(a.instanceName, b.instanceName));
  }, [data, sort, followedVersion]);
}

function getComparator(column: SortColumn, followedVersion: FollowedVersion | null): (a: NamedInstanceInfo, b: NamedInstanceInfo) => number {
  switch (column) {
    case 'followedVersion': {
      const { name } = followedVersion!; // the column only exists with it
      return (a, b) => compareText(a.versions[name], b.versions[name]);
    }

    case 'hardware':
      return (a, b) => compareText(a.hardware.main ?? '', b.hardware.main ?? '');

    case 'instanceUptime':
      return (a, b) => a.instanceUptime - b.instanceUptime;

    case 'instanceName':
      return (a, b) => compareText(a.instanceName, b.instanceName);
  }
}
