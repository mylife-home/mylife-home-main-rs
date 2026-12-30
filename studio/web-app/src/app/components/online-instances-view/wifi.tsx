import { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';
import Box from '@mui/material/Box';
import Typography from '@mui/material/Typography';
import SignalWifi0BarIcon from '@mui/icons-material/SignalWifi0Bar';
import SignalWifi1BarIcon from '@mui/icons-material/SignalWifi1Bar';
import SignalWifi2BarIcon from '@mui/icons-material/SignalWifi2Bar';
import SignalWifi3BarIcon from '@mui/icons-material/SignalWifi3Bar';
import SignalWifi4BarIcon from '@mui/icons-material/SignalWifi4Bar';

import { AppState } from '../../store/types';
import { getInstanceInfo } from '../../store/online-instances-view/selectors';

const Wifi: FunctionComponent<{ instanceName: string }> = ({ instanceName }) => {
  const instanceInfo = useInstanceInfo(instanceName)
  if (!instanceInfo?.wifi || !instanceInfo.capabilities.includes('wifi-client')) {
    return null;
  }

  const { wifi } = instanceInfo;
  const SignalWifiIcon = getSignalWifiIcon(wifi.rssi);

  return (
    <Box sx={{ display: 'flex' }}>
      <SignalWifiIcon />
      <Typography sx={{ ml: 1 }}>{wifi.rssi} dBm</Typography>
    </Box>
  );
};

export default Wifi;

function useInstanceInfo(instanceName: string) {
  return useSelector((appState: AppState) => getInstanceInfo(appState, instanceName));
}

function getSignalWifiIcon(rssi: number) {
  // https://www.metageek.com/training/resources/wifi-signal-strength-basics/
  if (rssi >= -30) {
    return SignalWifi4BarIcon;
  } else if (rssi >= -67) {
    return SignalWifi3BarIcon;
  } else if (rssi >= -70) {
    return SignalWifi2BarIcon;
  } else if (rssi >= -80) {
    return SignalWifi1BarIcon;
  } else {
    return SignalWifi0BarIcon;
  }
}
