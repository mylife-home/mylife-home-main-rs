import { FunctionComponent, PropsWithChildren, ReactNode } from 'react';
import { styled } from '@mui/material/styles';
import Chip from '@mui/material/Chip';
import SvgIcon from '@mui/material/SvgIcon';
import Typography from '@mui/material/Typography';

import { InstanceIcon, PluginIcon, ComponentIcon } from '../../lib/icons';
import { SelectionType } from '../common';

const ICONS_BY_TYPE: { [type in SelectionType]: typeof SvgIcon } = {
  instance: InstanceIcon,
  plugin: PluginIcon,
  component: ComponentIcon,
};

const TitleRoot = styled('div')(({ theme }) => ({
  display: 'flex',
  alignItems: 'center',
  gap: theme.spacing(2),
  marginBottom: theme.spacing(2),
}));

export const Title: FunctionComponent<{ type: SelectionType; title: string; usage?: string }> = ({ type, title, usage }) => {
  const Icon = ICONS_BY_TYPE[type];

  return (
    <TitleRoot>
      <Icon />
      <Typography variant="h6">{title}</Typography>
      {usage && <Chip size="small" label={usage} />}
    </TitleRoot>
  );
};

const SectionTitle = styled('div')(({ theme }) => ({
  display: 'flex',
  alignItems: 'center',
  gap: theme.spacing(1),
  marginTop: theme.spacing(4),
  color: theme.palette.primary.main,
  fontWeight: theme.typography.fontWeightMedium,
}));

/** Rows of a name, a value and a comment, aligned in columns */
export const Fields = styled('div')(({ theme }) => ({
  display: 'grid',
  gridTemplateColumns: `max-content minmax(${theme.spacing(28)}, max-content) minmax(${theme.spacing(25)}, 1fr)`,
  columnGap: theme.spacing(6),
  alignItems: 'center',
  overflowWrap: 'anywhere',

  '& > *': {
    minHeight: theme.spacing(6),
    display: 'flex',
    alignItems: 'center',
  },

  '& > .secondary': {
    color: theme.palette.text.secondary,
  },

  '& > .strong': {
    fontWeight: theme.typography.fontWeightBold,
  },

  '& > .wide': {
    gridColumn: 'span 2',
  },
}));

/** Not shown when it is empty */
export const Section: FunctionComponent<PropsWithChildren<{ icon: typeof SvgIcon; title: string; count: number }>> = ({ icon: Icon, title, count, children }) => count > 0 && (
  <>
    <SectionTitle>
      <Icon fontSize="small" />
      {title}
    </SectionTitle>

    <Fields>{children}</Fields>
  </>
);

/** Information about the selected item */
export const Info: FunctionComponent<{ name: string; value: ReactNode }> = ({ name, value }) => (
  <>
    <span className="secondary">{name}</span>
    <span className="wide">{value || '-'}</span>
  </>
);

/** Name, type and description of a state, an action or a configuration item, with its value if any */
export const Item: FunctionComponent<{ name: string; valueType: string; description: string | null; value?: ReactNode; strong?: boolean }> = ({ name, valueType, description, value, strong }) => {
  const type = valueType.replace(/,/g, ',\u200b'); // a long enum is cut between its values
  const comment = description ? `${type} - ${description}` : type;

  return (
    <>
      <span>{name}</span>
      {value !== undefined && <span className={strong ? 'strong' : undefined}>{value}</span>}
      <span className={value === undefined ? 'secondary wide' : 'secondary'}>{comment}</span>
    </>
  );
};
