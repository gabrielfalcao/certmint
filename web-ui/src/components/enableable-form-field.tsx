import Button from 'react-bootstrap/Button';
import Col from 'react-bootstrap/Col';
import Container from 'react-bootstrap/Container';
import Form from 'react-bootstrap/Form';
import Nav from 'react-bootstrap/Nav';
import NavDropdown from 'react-bootstrap/NavDropdown';
import Navbar from 'react-bootstrap/Navbar';
import React, { useState } from 'react';
import Row from 'react-bootstrap/Row';
import { css } from '@emotion/react';

export interface EnableAbleFieldProps {
  id: string;
  label: string;
  type: string;
  placeholder: string;
  enabled: boolean;
  children: ReactNode;
}

export const EnableAbleField = (props: EnableAbleFieldProps) => {
  const { id, label, placeholder, children } = props;
  const type = props?.type ?? 'text';
  const [value, setValue] = useState('');
  const [enabled, setEnabled] = useState(false);
  return (
    <Form.Group className="enableable-field">
      <Form.Check
        type="checkbox"
        label={label.toUpperCase()}
        onChange={() => {
          setEnabled(!enabled);
        }}
      />
      <Form.Control
        id={id}
        type={type}
        value={value}
        placeholder={placeholder}
        disabled={!enabled}
      />
    </Form.Group>
  );
};

export default EnableAbleField;
