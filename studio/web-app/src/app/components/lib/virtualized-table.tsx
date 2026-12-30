import React, { FunctionComponent, ReactElement, ReactNode } from 'react';
import { Column, Table, TableCellDataGetter } from 'react-virtualized';
import TableCell from '@mui/material/TableCell';
import { styled } from '@mui/material/styles';

import AutoSizer from './auto-sizer';

const Root = styled('div')({
  '& .ReactVirtualized__Table__headerRow, & .ReactVirtualized__Table__row, & .MuiTableCell-root': {
    display: 'flex',
    alignItems: 'center',
    boxSizing: 'border-box',
  },

  '& .MuiTableCell-root': {
    flex: 1,
  },
});

type Renderer = ReactElement | string | ((...args: any[]) => (ReactElement | string));

export interface ColumnDefinition {
  dataKey: string;
  cellRenderer?: Renderer;
  headerRenderer: Renderer;
  width?: number;
  headerProps?: object;
  cellProps?: object;
  cellDataGetter?: TableCellDataGetter;
}

export interface VirtualizedTableProps {
  className?: string;
  data: any[];
  columns: ColumnDefinition[];
  rowHeight?: number;
  headerHeight?: number;
}

const VirtualizedTable: FunctionComponent<VirtualizedTableProps> = ({ data, columns, headerHeight = 32, rowHeight = 32, ...props }) => {
  const rowGetter = ({ index }: { index: number }) => data[index];

  return (
    <Root {...props}>
      <AutoSizer>
        {({ height, width }) => (
          <Table height={height} width={width} rowGetter={rowGetter} rowCount={data.length} rowHeight={rowHeight} headerHeight={headerHeight}>
            {columns.map(({ dataKey, headerRenderer, cellRenderer, width: colWidth, headerProps, cellProps, ...props }) => {
              if (!colWidth) {
                colWidth = computeColumnWidth(width, columns);
              }

              return (
                <Column
                  key={dataKey}
                  dataKey={dataKey}
                  headerRenderer={() => (
                    <TableCell component='div' variant='head' style={{ height: headerHeight }} {...runPropGetter(headerProps, dataKey)}>
                      {runRenderer(headerRenderer, dataKey)}
                    </TableCell>
                  )}
                  cellRenderer={({ cellData }) => (
                    <TableCell component='div' variant='body' style={{ height: rowHeight }} {...runPropGetter(cellProps, cellData, dataKey)}>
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
    </Root>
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
