import { FunctionComponent } from 'react';
import Typography from '@mui/material/Typography';
import Tooltip, { TooltipProps } from '@mui/material/Tooltip';
import DialogTitle from '@mui/material/DialogTitle';
import DialogContent from '@mui/material/DialogContent';
import DialogContentText from '@mui/material/DialogContentText';

import { addLineBreaks } from '../lib/add-line-breaks';
import VirtualizedTable, { ColumnDefinition } from '../lib/virtualized-table';
import { LogItem, LogError } from '../../store/online-logs/types';
import { findLevelByValue, getLevelStyle } from './levels';

const Table: FunctionComponent<{ data: LogItem[]; }> = ({ data }) => {
  const levelRenderer = (value: number) => (
    <Level value={value} />
  );

  const messageRenderer = (value: string) => (
    <Message value={value} />
  );

  const errorRenderer = (value: LogError) => (
    <Error value={value} />
  );

  const columns: ColumnDefinition[] = [
    { dataKey: 'time', width: 150, headerRenderer: 'Date/Heure', cellDataGetter: ({ rowData }) => formatTimestamp(rowData.time) },
    { dataKey: 'level', width: 100, headerRenderer: 'Niveau', cellRenderer: levelRenderer },
    { dataKey: 'instanceName', width: 200, headerRenderer: 'Instance' },
    { dataKey: 'name', width: 500, headerRenderer: 'Nom' },
    { dataKey: 'msg', headerRenderer: 'Message', cellRenderer: messageRenderer },
    { dataKey: 'err', headerRenderer: 'Erreur', cellRenderer: errorRenderer },
  ];

  return (
    <VirtualizedTable data={data} columns={columns} />
  );
};

export default Table;

const Level: FunctionComponent<{ value: number }> = ({ value }) => {
  const level = findLevelByValue(value);
  const levelDisplay = level ? level.id.toUpperCase() : `${value}`;

  return (
    <Typography variant='body2' sx={(theme) => getLevelStyle(theme, level)}>
      {levelDisplay}
    </Typography>
  );
};

// Shows a long text on a white background
const TextTooltip: FunctionComponent<TooltipProps> = (props) => (
  <Tooltip {...props} slotProps={{ tooltip: { sx: { color: 'rgba(0, 0, 0, 0.87)', backgroundColor: 'common.white', boxShadow: 1, maxWidth: 'calc(100vw - 64px)' } } }} />
);

const Message: FunctionComponent<{ value: string }> = ({ value }) => {
  return (
    <TextTooltip title={
      <>
        <DialogContent>
          <DialogContentText>
            {addLineBreaks(value)}
          </DialogContentText>
        </DialogContent>
      </>
    }>
      <Typography variant='body2' noWrap>
        {value}
      </Typography>
    </TextTooltip>
  );
};

const Error: FunctionComponent<{ value: LogError }> = ({ value }) => {
  if(!value) {
    return null;
  }

  return (
    <TextTooltip title={
      <>
        <DialogTitle>
          {value.message}
        </DialogTitle>
        <DialogContent>
          <DialogContentText>
            {addLineBreaks(value.stack)}
          </DialogContentText>
        </DialogContent>
      </>
    }>
      <Typography variant='body2' noWrap>
        {value.message}
      </Typography>
    </TextTooltip>
  );
};

function formatTimestamp(value: Date) {
  return value.toLocaleString('fr-FR');
}
