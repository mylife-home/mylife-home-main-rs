import { FunctionComponent, memo, useMemo, useState } from 'react';
import { useSelector } from 'react-redux';

import { styled } from '@mui/material/styles';
import Table from '@mui/material/Table';
import TableBody from '@mui/material/TableBody';
import TableCell from '@mui/material/TableCell';
import TableContainer from '@mui/material/TableContainer';
import TableHead from '@mui/material/TableHead';
import TableRow from '@mui/material/TableRow';

import { AppState } from '../../store/types';
import { getComponent, getPlugin } from '../../store/online-components-view/selectors';
import { compareText } from '../lib/compare-text';
import SortableHeader, { Sort } from '../lib/sortable-header';
import { Selection } from './common';
import SelectionLink from './selection-link';
import StateValue from './state-value';

const Root = styled(TableContainer)(({ theme }) => ({
  height: '100%',

  // The columns must not move when a value changes
  '& .MuiTable-root': {
    tableLayout: 'fixed',
  },

  '& .MuiTableCell-root': {
    height: theme.spacing(7),
    paddingTop: 0,
    paddingBottom: 0,
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
  },

  '& .name': { width: '20%' },
  '& .instance': { width: '18%' },
  '& .plugin': { width: '18%' },

  '& .MuiTableBody-root .MuiTableRow-root': {
    cursor: 'pointer',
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
}));

export interface ListItem {
  id: string;
  name: string;
  instance: string;
  plugin: string;
  usage: string;
}

type SortColumn = 'name' | 'instance' | 'plugin';

interface ListProps {
  items: ListItem[];
  selection: Selection | null;
  onSelect: (selection: Selection) => void; // must be stable
}

const List: FunctionComponent<ListProps> = ({ items, selection, onSelect }) => {
  const [sort, setSort] = useState<Sort<SortColumn>>({ column: 'name', direction: 'asc' });
  const sortedItems = useSortedItems(items, sort);

  return (
    <Root>
      <Table stickyHeader>

        <colgroup>
          <col className='name' />
          <col />
          <col className='instance' />
          <col className='plugin' />
        </colgroup>

        <TableHead>
          <TableRow>
            <SortableHeader sort={sort} setSort={setSort} column='name' title='Composant' />
            <TableCell>{'États'}</TableCell>
            <SortableHeader sort={sort} setSort={setSort} column='instance' title='Instance' />
            <SortableHeader sort={sort} setSort={setSort} column='plugin' title='Plugin' />
          </TableRow>
        </TableHead>

        <TableBody>
          {sortedItems.map(({ id }) => (
            <Row key={id} id={id} selected={selection?.type === 'component' && selection.id === id} onSelect={onSelect} />
          ))}
        </TableBody>

      </Table>
    </Root>
  );
};

export default List;

interface RowProps {
  id: string;
  selected: boolean;
  onSelect: (selection: Selection) => void;
}

const Row = memo<RowProps>(({ id, selected, onSelect }) => {
  const component = useSelector((state: AppState) => getComponent(state, id));
  const plugin = useSelector((state: AppState) => getPlugin(state, component.plugin));

  return (
    <TableRow hover selected={selected} onClick={() => onSelect({ type: 'component', id, display: component.display })}>
      <TableCell title={component.display}>{component.display}</TableCell>
      <TableCell>
        {plugin.stateIds.map((name, index) => (
          <span key={name}>
            <span className='secondary'>{index > 0 && ' · '}{name} </span>
            <StateValue component={id} name={name} />
          </span>
        ))}
      </TableCell>
      <TableCell>
        <SelectionLink target={{ type: 'instance', id: component.instance, display: component.instance }} onSelect={onSelect} color="inherit" underline="hover" />
      </TableCell>
      <TableCell>
        <SelectionLink target={{ type: 'plugin', id: plugin.id, display: plugin.display }} onSelect={onSelect} color="inherit" underline="hover" />
      </TableCell>
    </TableRow>
  );
});

function useSortedItems(items: ListItem[], { column, direction }: Sort<SortColumn>) {
  return useMemo(() => {
    const factor = direction === 'asc' ? 1 : -1;
    return [...items].sort((a, b) => factor * compareText(a[column], b[column]) || compareText(a.name, b.name));
  }, [items, column, direction]);
}
