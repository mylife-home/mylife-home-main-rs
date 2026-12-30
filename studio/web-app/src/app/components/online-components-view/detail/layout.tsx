import { FunctionComponent } from 'react';
import { styled } from '@mui/material/styles';
import Typography from '@mui/material/Typography';
import Divider from '@mui/material/Divider';
import SvgIcon from '@mui/material/SvgIcon';

import { Title as BaseTitle } from '../../lib/main-view-layout';
import { NodeType, ICONS_BY_TYPE } from '../common';

export const Title: FunctionComponent<{ type?: NodeType; title: string; }> = ({ type, title }) => (
  <BaseTitle icon={type && ICONS_BY_TYPE[type]} text={title} />
);

export const SectionDivider: FunctionComponent = () => <Divider sx={{ my: 2 }} />;

const ItemRoot = styled('div')(({ theme }) => ({
  display: 'flex',
  alignItems: 'center',

  '&& *': {
    marginRight: theme.spacing(1),
  },
}));

interface ItemProps {
  className?: string;
  icon?: typeof SvgIcon;
  value: string; 
};

const Item: FunctionComponent<ItemProps> = ({ className, icon, value }) => {
  const Icon = icon;
  return (
    <ItemRoot className={className}>
      {Icon && (<Icon fontSize='small' />)}
      <Typography>
        {value}
      </Typography>
    </ItemRoot>
  );
};

export const SectionTitle = styled(Item)(({ theme }) => ({
  marginBottom: theme.spacing(2),
}));

export const Count: FunctionComponent<{ icon?: typeof SvgIcon; value: number; singular: string; plural: string; }> = ({ icon, value, singular, plural }) => (
  <Item icon={icon} value={`${value} ${value > 1 ? plural : singular}`} />
);

export const NameValue: FunctionComponent<{ icon?: typeof SvgIcon; name: string; value: string | null; }> = ({ icon, name, value }) => (
  <Item icon={icon} value={`${name} : ${value || '<non défini>'}`} />
);
