import { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';
import Typography from '@mui/material/Typography';
import CloseIcon from '@mui/icons-material/Close';
import CheckIcon from '@mui/icons-material/Check';
import HourglassEmptyIcon from '@mui/icons-material/HourglassEmpty';

import { name } from '../../../../../package.json';
import { isOnline, getRunningRequestsIds } from '../../../store/status/selectors';
import { isTransportConnected } from '../../../store/online-status/selectors';
import StatusBar, { StatusSeparator, StatusItem } from '../../lib/status-bar';
import Git from './git';

const Status: FunctionComponent = () => {
  return (
    <StatusBar>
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
  const online = useSelector(isOnline);

  return (
    <StatusItem>
      <Typography>{`Connexion `}</Typography>
      {online ? <CheckIcon /> : <CloseIcon color="error" />}
    </StatusItem>
  );
};

const TransportConnection: FunctionComponent = () => {
  const online = useSelector(isTransportConnected);

  return (
    <StatusItem>
      <Typography>{`Connexion au bus `}</Typography>
      {online ? <CheckIcon /> : <CloseIcon color="error" />}
    </StatusItem>
  );
};

const RunningRequests: FunctionComponent = () => {
  const ids = useSelector(getRunningRequestsIds);
  // TODO: popup with requests detail (when it becomes relevant)

  const count = ids.length;
  const name = count > 1 ? 'requêtes' : 'requête';

  return (
    <StatusItem>
      <Typography>{`${count} ${name} en cours `}</Typography>
      {count > 0 ? <HourglassEmptyIcon color="warning" /> : <CheckIcon />}
    </StatusItem>
  );
};
