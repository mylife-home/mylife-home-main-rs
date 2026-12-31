import { FunctionComponent, MouseEvent, useEffect, useRef, useState } from 'react';
import { styled } from '@mui/material/styles';
import Link, { LinkProps } from '@mui/material/Link';
import Popper from '@mui/material/Popper';

import { LinkTarget, Selection } from './common';
import Instance from './detail/instance';
import Plugin from './detail/plugin';

const HOVER_DELAY = 500; // ms, for the tooltips not to follow the mouse over the list

const DetailTooltip = styled(Popper)(({ theme }) => ({
  zIndex: theme.zIndex.tooltip,
  pointerEvents: 'none',
  boxSizing: 'border-box',
  maxWidth: theme.spacing(125),
  maxHeight: '80vh',
  overflow: 'hidden',
  padding: theme.spacing(3, 4),
  borderRadius: theme.shape.borderRadius,
  backgroundColor: theme.palette.background.paper,
  boxShadow: theme.shadows[4],
}));

interface SelectionLinkProps extends Pick<LinkProps, 'color' | 'underline'> {
  target: LinkTarget;
  onSelect: (selection: Selection) => void;
}

/** Link to an instance or a plugin, which shows its detail on hover */
const SelectionLink: FunctionComponent<SelectionLinkProps> = ({ target, onSelect, ...props }) => {
  const { hovered, enter, leave } = useHover();

  const handleClick = (e: MouseEvent) => {
    e.stopPropagation(); // the link can be in a row which selects something else
    leave();
    onSelect(target);
  };

  return (
    <>
      <Link component="button" variant="body2" align="left" onClick={handleClick} onMouseEnter={enter} onMouseLeave={leave} {...props}>
        {target.display}
      </Link>

      {/* Created on hover only: a Tooltip on each link makes a long list slow to show */}
      {hovered && (
        <DetailTooltip open anchorEl={hovered} placement="bottom-start">
          <LinkedDetail target={target} />
        </DetailTooltip>
      )}
    </>
  );
};

export default SelectionLink;

// Without links: the mouse cannot go on a tooltip
const LinkedDetail: FunctionComponent<{ target: LinkTarget }> = ({ target: { type, id } }) => {
  switch (type) {
    case 'instance':
      return <Instance id={id} renderLink={target => target.display} />;
    case 'plugin':
      return <Plugin id={id} renderLink={target => target.display} />;
  }
};

/** Gives the element once the mouse has stayed on it */
function useHover() {
  const [hovered, setHovered] = useState<HTMLElement | null>(null);
  const timerRef = useRef<number>(undefined);

  useEffect(() => () => clearTimeout(timerRef.current), []);

  const enter = ({ currentTarget }: MouseEvent<HTMLElement>) => {
    clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => setHovered(currentTarget), HOVER_DELAY);
  };

  const leave = () => {
    clearTimeout(timerRef.current);
    setHovered(null);
  };

  return { hovered, enter, leave };
}
