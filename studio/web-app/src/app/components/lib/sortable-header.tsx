import TableCell from '@mui/material/TableCell';
import TableSortLabel from '@mui/material/TableSortLabel';

export interface Sort<TColumn extends string> {
  column: TColumn;
  direction: 'asc' | 'desc';
}

interface SortableHeaderProps<TColumn extends string> {
  column: TColumn;
  title: string;
  sort: Sort<TColumn>;
  setSort: (newSort: Sort<TColumn>) => void;
}

/** Header cell of a table, a click sorts by its column */
function SortableHeader<TColumn extends string>({ column, title, sort, setSort }: SortableHeaderProps<TColumn>) {
  const active = sort.column === column;

  return (
    <TableCell sortDirection={active ? sort.direction : false}>
      <TableSortLabel
        active={active}
        direction={active ? sort.direction : undefined}
        onClick={() => setSort({ column, direction: active && sort.direction === 'asc' ? 'desc' : 'asc' })}
      >
        {title}
      </TableSortLabel>
    </TableCell>
  );
}

export default SortableHeader;
