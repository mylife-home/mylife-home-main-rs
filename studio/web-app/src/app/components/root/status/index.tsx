import React, { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';
import { makeStyles } from 'tss-react/mui';
import Typography from '@mui/material/Typography';
import CloseIcon from '@mui/icons-material/Close';
import CheckIcon from '@mui/icons-material/Check';
import HourglassEmptyIcon from '@mui/icons-material/HourglassEmpty';

import { name } from '../../../../../package.json';
import { isOnline, getRunningRequestsIds } from '../../../store/status/selectors';
import { isTransportConnected } from '../../../store/online-status/selectors';
import StatusBar, { StatusSeparator, StatusItem } from '../../lib/status-bar';
import Git from './git';

const useStyles = makeStyles()((theme) => ({
  errorIcon: {
    color: theme.palette.error.main,
  },
  waitingIcon: {
    color: theme.palette.warning.main,
  }
}));

const Status: FunctionComponent<{ className?: string }> = ({ className }) => {
  return (
    <StatusBar className={className}>
      <Git />

      <StatusSeparator />

      <Version />

      <StatusSeparator />

      <RunningRequests />
      <Connection />
      <TransportConnection />
    </StatusBar>
  );
};

export default Status;

const Version: FunctionComponent = () => {
  return <Typography>{`${name} v${__APP_VERSION__}`}</Typography>;
};

const Connection: FunctionComponent = () => {
  const { classes } = useStyles();
  const online = useSelector(isOnline);

  return (
    <StatusItem>
      <Typography>{`Connexion `}</Typography>
      {online ? <CheckIcon /> : <CloseIcon className={classes.errorIcon} />}
    </StatusItem>
  );
};

const TransportConnection: FunctionComponent = () => {
  const { classes } = useStyles();
  const online = useSelector(isTransportConnected);

  return (
    <StatusItem>
      <Typography>{`Connexion au bus `}</Typography>
      {online ? <CheckIcon /> : <CloseIcon className={classes.errorIcon} />}
    </StatusItem>
  );
};

const RunningRequests: FunctionComponent = () => {
  const { classes } = useStyles();
  const ids = useSelector(getRunningRequestsIds);
  // TODO: popup with requests detail (when it becomes relevant)

  const count = ids.length;
  const name = count > 1 ? 'requêtes' : 'requête';

  return (
    <StatusItem>
      <Typography>{`${count} ${name} en cours `}</Typography>
      {count > 0 ? <HourglassEmptyIcon className={classes.waitingIcon} /> : <CheckIcon />}
    </StatusItem>
  );
};
