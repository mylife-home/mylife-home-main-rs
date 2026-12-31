import { FunctionComponent } from 'react';
import humanizeDuration from 'humanize-duration';
import Tooltip from '@mui/material/Tooltip';

import { addLineBreaks } from '../lib/add-line-breaks';
import { NamedInstanceInfo } from '../../store/online-instances-view/types';

// 2 h 5 min
const formatShortDuration = humanizeDuration.humanizer({
  language: 'short',
  languages: { short: { d: () => 'j', h: () => 'h', m: () => 'min' } },
  units: ['d', 'h', 'm'],
  delimiter: ' ',
  largest: 2,
  round: true,
});

const DATE_TIME_FORMAT: Intl.DateTimeFormatOptions = { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit' };

const Uptime: FunctionComponent<{ instance: NamedInstanceInfo }> = ({ instance }) => {
  if (instance.offlineSince !== null) {
    const since = new Date(instance.offlineSince);

    return (
      <Tooltip title={since.toLocaleString('fr-FR')}>
        <span className='offline-since'>
          hors ligne depuis {since.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' })}
        </span>
      </Tooltip>
    );
  }

  const details = [
    `Démarrage de l'instance : ${formatStart(instance.instanceUptime)}`,
    `Démarrage du système : ${formatStart(instance.systemUptime)}`,
  ];

  return (
    <Tooltip title={addLineBreaks(details)}>
      <span>
        {formatShortDuration(roundUptime(instance.instanceUptime))}
      </span>
    </Tooltip>
  );
};

export default Uptime;

// convert from seconds to milliseconds + round to minute, because refresh is every 60 secs
function roundUptime(uptime: number) {
  return Math.round(uptime / 60) * 60 * 1000;
}

function formatStart(uptime: number) {
  return new Date(Date.now() - roundUptime(uptime)).toLocaleString('fr-FR', DATE_TIME_FORMAT);
}
