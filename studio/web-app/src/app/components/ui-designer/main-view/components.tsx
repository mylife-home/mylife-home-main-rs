import { FunctionComponent, useState } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';
import Accordion from '@mui/material/Accordion';
import AccordionSummary from '@mui/material/AccordionSummary';
import AccordionDetails from '@mui/material/AccordionDetails';
import Typography from '@mui/material/Typography';
import ExpandMoreIcon from '@mui/icons-material/ExpandMore';

import { Container, Title } from '../../lib/main-view-layout';
import { ComponentIcon, StateIcon, ActionIcon } from '../../lib/icons';
import { useTabSelector } from '../../lib/use-tab-selector';
import { AppState } from '../../../store/types';
import { getComponentsIds, getComponentAndPlugin } from '../../../store/ui-designer/selectors';
import { type Member, MemberType } from '../../../api/component-model';

const ComponentList = styled('div')(({ theme }) => ({
  width: 500,
  overflowY: 'auto',

  '& .component, & .member': {
    display: 'flex',
    alignItems: 'center',
  },

  '& .component-id': {
    width: 200,
  },

  '& .component-description': {
    width: 200,
    marginLeft: theme.spacing(4),
  },

  '& .members': {
    display: 'flex',
    flexDirection: 'column',
  },

  '& .member-name': {
    width: 80,
    marginLeft: theme.spacing(4),
    marginRight: theme.spacing(4),
  },

  '& .member-type': {
    width: 200,
  },
}));

const Components: FunctionComponent = () => {
  const componentsIds = useTabSelector(getComponentsIds);
  const [selection, setSelection] = useState<string | null>(null);
  
  const createSelectHandler = (id: string) => () => {
    setSelection(selection => selection === id ? null : id);
  };

  return (
    <Container
      title={
        <Title text="Composants" icon={ComponentIcon} />
      }
    >
      <ComponentList>
        {componentsIds.map((id) => (
          <ComponentItem key={id} id={id} selected={id === selection} select={createSelectHandler(id)} />
        ))}
      </ComponentList>
    </Container>
  );
};

export default Components;

const ComponentItem: FunctionComponent<{ id: string; selected: boolean; select: () => void; }> = ({ id, selected, select }) => {
  const { component, plugin } = useSelector((state: AppState) => getComponentAndPlugin(state, id))!; // only existing components are listed
  const text = plugin.description ? `${plugin.module}:${plugin.name} - ${plugin.description}` : `${plugin.module}:${plugin.name}`;

  return (
    <Accordion expanded={selected} onChange={select}>

      <AccordionSummary expandIcon={<ExpandMoreIcon />}>
        <div className="component">
          <Typography className="component-id">{component.componentId}</Typography>
          <Typography className="component-description" variant="body2" color="textSecondary">{text}</Typography>
        </div>
      </AccordionSummary>

      <AccordionDetails className="members">
        {Object.entries(plugin.members).map(([id, member]) => (
          <ComponentMember key={id} id={id} member={member} />
        ))}
      </AccordionDetails>
    </Accordion>
  )
};

const MEMBER_ICON = {
  [MemberType.STATE]: StateIcon,
  [MemberType.ACTION]: ActionIcon,
};

const ComponentMember: FunctionComponent<{ id: string, member: Member }> = ({ id, member }) => {
  const Icon = MEMBER_ICON[member.memberType];
  return (
    <div className="member">
      <Icon />
      <Typography className="member-name">{id}</Typography>
      <Typography className="member-type" variant="body2" color="textSecondary">{member.valueType}</Typography>
    </div>
  );
};
