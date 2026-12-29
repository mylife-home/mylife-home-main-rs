import React, { FunctionComponent, ReactElement, ReactNode } from 'react';
import { Column, Table, TableCellDataGetter } from 'react-virtualized';
import { TableCell } from '@mui/material';
import { makeStyles } from 'tss-react/mui';

import AutoSizer from './auto-sizer';

const useStyles = makeStyles()(theme => ({
  container: {
    display: 'flex',
    alignItems: 'center',
    boxSizing: 'border-box'
  },
  row: {
  },
  clickableRow: {
    // https://github.com/mui-org/material-ui/blob/master/packages/material-ui/src/TableRow/TableRow.js
    '&:hover': {
      cursor: 'pointer',
      backgroundColor:
        theme.palette.mode === 'light'
          ? 'rgba(0, 0, 0, 0.07)' // grey[200]
          : 'rgba(255, 255, 255, 0.14)',
    }
  },
  cell: {
    flex: 1
  }
}));

type Renderer = ReactElement | string | ((...args: any[]) => (ReactElement | string));

export interface ColumnDefinition {
  dataKey: string;
  cellRenderer?: Renderer;
  cellClassName?: string;
  headerRenderer: Renderer;
  headerClassName?: string;
  width?: number;
  headerProps?: object;
  cellProps?: object;
  cellDataGetter?: TableCellDataGetter;
}

export interface VirtualizedTableProps {
  className?: string;
  data: any[];
  rowClassName?: string;
  columns: ColumnDefinition[];
  rowHeight?: number;
  headerHeight?: number;
  onRowClick?: (rowData: any, rowIndex: any) => void;
}

const VirtualizedTable: FunctionComponent<VirtualizedTableProps> = ({ data, columns, rowClassName, headerHeight = 32, rowHeight = 32, onRowClick, ...props }) => {
  const { classes, cx } = useStyles();
  const rowIndexClassName = (({ index }: { index: number }) => cx(classes.container, classes.row, !!onRowClick && classes.clickableRow, runPropGetter(rowClassName, data[index], index)));
  const rowGetter = ({ index }: { index: number }) => data[index];

  return (
    <div {...props}>
      <AutoSizer>
        {({ height, width }) => (
          <Table height={height} width={width} rowClassName={rowIndexClassName} rowGetter={rowGetter} rowCount={data.length} rowHeight={rowHeight} headerHeight={headerHeight}>
            {columns.map(({ dataKey, headerRenderer, headerClassName, cellRenderer, cellClassName, width: colWidth, headerProps, cellProps, ...props }) => {
              if (!colWidth) {
                colWidth = computeColumnWidth(width, columns);
              }

              return (
                <Column
                  key={dataKey}
                  dataKey={dataKey}
                  headerRenderer={() => (
                    <TableCell component='div' className={cx(classes.container, classes.cell, runPropGetter(headerClassName, dataKey))} variant='head' style={{ height: headerHeight }} {...runPropGetter(headerProps, dataKey)}>
                      {runRenderer(headerRenderer, dataKey)}
                    </TableCell>
                  )}
                  cellRenderer={({ rowData, cellData, rowIndex }) => (
                    <TableCell onClick={onRowClick && (() => onRowClick(rowData, rowIndex))} component='div' className={cx(classes.container, classes.cell, runPropGetter(cellClassName, cellData, dataKey))} variant='body' style={{ height: rowHeight }} {...runPropGetter(cellProps, cellData, dataKey)}>
                      {runRenderer(cellRenderer || identity, cellData, dataKey)}
                    </TableCell>
                  )}
                  width={colWidth}
                  {...props}
                />
              );
            })}
          </Table>
        )}
      </AutoSizer>
    </div>
  );
};

export default VirtualizedTable;

function identity<T>(x: T) {
  return x;
}

function computeColumnWidth(tableWidth: number, columns: ColumnDefinition[]) {
  // compute space left
  let unsetCount = columns.length;
  let specLeft = tableWidth;
  for(const { width } of columns) {
    if(!width) {
      continue;
    }
    --unsetCount;
    specLeft -= width;
  }

  const colWidth = specLeft / unsetCount;
  return Math.max(0, colWidth);
}

function runRenderer(value: ReactNode | ((...args: any[]) => ReactNode), ...args: any[]) {
  value = runPropGetter(value, ...args);

  if(typeof value !== 'string') {
    return value;
  }
  return (
    <React.Fragment>
      {value}
    </React.Fragment>
  );
}

function runPropGetter<T>(value: T | ((...args: any[]) => T), ...args: any[]) {
  if(!value) {
    return;
  }
  if(value instanceof Function) {
    value = value(...args);
  }
  return value;
}
