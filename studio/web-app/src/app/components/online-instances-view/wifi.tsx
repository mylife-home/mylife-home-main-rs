import { FunctionComponent } from 'react';
import Box from '@mui/material/Box';
import SignalWifi0BarIcon from '@mui/icons-material/SignalWifi0Bar';
import SignalWifi1BarIcon from '@mui/icons-material/SignalWifi1Bar';
import SignalWifi2BarIcon from '@mui/icons-material/SignalWifi2Bar';
import SignalWifi3BarIcon from '@mui/icons-material/SignalWifi3Bar';
import SignalWifi4BarIcon from '@mui/icons-material/SignalWifi4Bar';

import { NamedInstanceInfo } from '../../store/online-instances-view/types';

const Wifi: FunctionComponent<{ instance: NamedInstanceInfo }> = ({ instance }) => {
  const { wifi } = instance;
  if (!wifi || !instance.capabilities.includes('wifi-client')) {
    return null;
  }

  const SignalWifiIcon = getSignalWifiIcon(wifi.rssi);

  return (
    <Box sx={{ display: 'flex', alignItems: 'center', gap: 1 }}>
      <SignalWifiIcon color="action" sx={{ fontSize: 16 }} />
      {wifi.rssi} dBm
    </Box>
  );
};

export default Wifi;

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
