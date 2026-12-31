import { FunctionComponent } from 'react';
import SvgIcon from '@mui/material/SvgIcon';
import Badge from '@mui/material/Badge';
import ArrowRightIcon from '@mui/icons-material/ArrowRight';
import ArrowLeftIcon from '@mui/icons-material/ArrowLeft';

import { InstanceIcon, ComponentIcon, StateIcon } from '../lib/icons';
import { HistoryItemType } from '../../store/online-history/types';

/** What an item is about */
export type Subject = 'instance' | 'component' | 'state';

export const SUBJECTS: { id: Subject; label: string }[] = [
  { id: 'instance', label: 'Instances' },
  { id: 'component', label: 'Composants' },
  { id: 'state', label: 'États' },
];

export function getSubject(type: HistoryItemType): Subject {
  switch (type) {
    case 'instance-set':
    case 'instance-clear':
      return 'instance';
    case 'component-set':
    case 'component-clear':
      return 'component';
    case 'state-set':
      return 'state';
  }
}

const BADGE_BY_MOVE = {
  set: { BadgeIcon: ArrowRightIcon, color: 'success.main' },
  clear: { BadgeIcon: ArrowLeftIcon, color: 'error.main' },
};

export const TypeIcon: FunctionComponent<{ type: HistoryItemType }> = ({ type }) => {
  const { Icon, move } = getTypeInfos(type);

  if (move === 'none') {
    return <Icon />;
  }

  const { BadgeIcon, color } = BADGE_BY_MOVE[move];

  return (
    <Badge badgeContent={<BadgeIcon />} slotProps={{ badge: { sx: { color } } }}>
      <Icon />
    </Badge>
  );
};

export function getTypeLabel(type: HistoryItemType) {
  return getTypeInfos(type).label;
}

function getTypeInfos(value: HistoryItemType): { Icon: typeof SvgIcon; move: 'set' | 'clear' | 'none'; label: string; } {
  switch (value) {
    case 'instance-set':
      return { Icon: InstanceIcon, move: 'set', label: 'Instance arrivée' };
    case 'instance-clear':
      return { Icon: InstanceIcon, move: 'clear', label: 'Instance partie' };
    case 'component-set':
      return { Icon: ComponentIcon, move: 'set', label: 'Composant arrivé' };
    case 'component-clear':
      return { Icon: ComponentIcon, move: 'clear', label: 'Composant parti' };
    case 'state-set':
      return { Icon: StateIcon, move: 'none', label: 'État changé' };
  }
}
