//
//  Copyright (C) 2025-2026, AdaCore
//  SPDX-License-Identifier: GPL-3.0-or-later
//

package com.adacore.gnatpolyglot.ada2proxy;

import com.adacore.gnatpolyglot.NativeType;
import com.adacore.gnatpolyglot.ada2proxy.proxy.AdaException;
import com.adacore.gnatpolyglot.ada2proxy.proxy.AdaProxy;
import com.adacore.gnatpolyglot.ada2proxy.proxy.AdaProxyVisitor;
import com.adacore.gnatpolyglot.ada2proxy.proxy.Array;
import com.adacore.gnatpolyglot.ada2proxy.proxy.Callback;
import com.adacore.gnatpolyglot.ada2proxy.proxy.Component;
import com.adacore.gnatpolyglot.ada2proxy.proxy.EnumLiteral;
import com.adacore.gnatpolyglot.ada2proxy.proxy.EnumType;
import com.adacore.gnatpolyglot.ada2proxy.proxy.GlobalVariable;
import com.adacore.gnatpolyglot.ada2proxy.proxy.Package;
import com.adacore.gnatpolyglot.ada2proxy.proxy.Record;
import com.adacore.gnatpolyglot.ada2proxy.proxy.SubpParam;
import com.adacore.gnatpolyglot.ada2proxy.proxy.Subprogram;
import com.adacore.gnatpolyglot.ada2proxy.proxy.Subtype;
import com.adacore.gnatpolyglot.proxy.ClassDecl;
import com.adacore.gnatpolyglot.proxy.ClassDecl.Inheritability;
import com.adacore.gnatpolyglot.proxy.Declaration;
import com.adacore.gnatpolyglot.proxy.EnumItem;
import com.adacore.gnatpolyglot.proxy.EnumerationDecl;
import com.adacore.gnatpolyglot.proxy.ExceptionDecl;
import com.adacore.gnatpolyglot.proxy.Field;
import com.adacore.gnatpolyglot.proxy.FullyQualifiedName;
import com.adacore.gnatpolyglot.proxy.FunctionDecl;
import com.adacore.gnatpolyglot.proxy.FunctionTypeExpr;
import com.adacore.gnatpolyglot.proxy.Module;
import com.adacore.gnatpolyglot.proxy.Name;
import com.adacore.gnatpolyglot.proxy.Parameter;
import com.adacore.gnatpolyglot.proxy.Proxy;
import com.adacore.gnatpolyglot.proxy.ProxyObject;
import com.adacore.gnatpolyglot.proxy.Transfer;
import com.adacore.gnatpolyglot.proxy.TypeExpr;
import com.adacore.gnatpolyglot.proxy.VTableEntry;
import com.adacore.libadalang.Libadalang;
import com.adacore.libadalang.Libadalang.BaseTypeDecl;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;

public class AdaProxyTranslator {

    public static Parameter makeParameter(
        Name name,
        BaseTypeDecl type,
        boolean isOutMode,
        Transfer transfer
    ) {
        TypeExpr typeRef = AdaAPI.makeTypeExpr(type);
        boolean isConst = false;
        // If the parameter has the mode ``in`` or default, it is constant.
        if (!isOutMode) isConst = true;
        // If the parameter is neither a scalar, an enum type, an access type, or has ``out`` or
        // ``in out`` mode, it must be a reference.
        NativeType nat = AdaAPI.checkNativeType(type);
        if (
            (!type.pIsEnumType(Libadalang.AdaNode.NONE)
                && !type.pIsAccessType(Libadalang.AdaNode.NONE)
                && (nat == null || nat == NativeType.STRING))
            || isOutMode
        ) typeRef = typeRef.makeReference(isConst);
        return new Parameter(name, typeRef, transfer);
    }

    private static class Visitor implements AdaProxyVisitor<ProxyObject> {

        private List<Declaration> declarations;

        AdaAPI api;

        public Visitor(AdaAPI api) {
            this.api = api;
        }

        private Inheritability getInheritability(Record rec) {
            if (rec.isAbstract()) return Inheritability.VIRTUAL;
            if (!rec.isShadowable(api)) {
                // Some tagged types may not be inheritable due to primitives that are not
                // overridable, but child types may be present in the proxy. Mark such types as
                // sealed.
                if (rec.childTypes.isEmpty()) return Inheritability.FINAL;
                else return Inheritability.SEALED;
            }
            return Inheritability.INHERITABLE;
        }

        @Override
        public Proxy visit(AdaProxy proxy) {
            List<Module> modules = new ArrayList<>(proxy.packages.size());
            for (var pack : proxy.packages) {
                modules.add((Module) pack.accept(this));
            }
            modules.add(
                new Module(new FullyQualifiedName(Name.fromLower("gnatpolyglot")), List.of())
            );
            modules.add(
                new Module(
                    new FullyQualifiedName(Name.fromLower("gnatpolyglot"), Name.fromLower("ada")),
                    List.of()
                )
            );
            modules.add(
                new Module(
                    new FullyQualifiedName(
                        Name.fromLower("gnatpolyglot"),
                        Name.fromLower("ada"),
                        Name.fromLower("arrays")
                    ),
                    ArrayCollector.getAllComponentTypes(proxy)
                        .stream()
                        .filter(c -> AdaAPI.checkNativeType(c) == null)
                        .flatMap(c ->
                            Array.memberFunctions(c)
                                .stream()
                                .map(f -> (Declaration) f)
                        )
                        .toList()
                )
            );
            return new Proxy(proxy.name, "ada", modules);
        }

        @Override
        public Module visit(Package pack) {
            declarations = new ArrayList<>(pack.declarations.size());

            for (var decl : pack.declarations) {
                Optional.ofNullable((Declaration) decl.accept(this)).ifPresent(d ->
                    declarations.add(d)
                );
            }

            return new Module(pack.getProxyFullyQualifiedName(), declarations);
        }

        @Override
        public FunctionDecl visit(Subprogram subprogram) {
            BaseTypeDecl returnType = subprogram.getReturnType();
            TypeExpr returnTypeExpr = AdaAPI.makeTypeExpr(returnType);
            if (!returnType.isNone() && returnType.pIsClasswide()) {
                // Returning classwides is cannot be supported in the proxy. Instead,
                // mark as returning a pointer to the specific class: this changes nothing
                // in the Ada glue as only an adresss is returned in the end.
                returnTypeExpr = returnTypeExpr.makePointer(false, true);
            }
            return new FunctionDecl(
                subprogram.getProxyFullyQualifiedName(),
                subprogram.getDoc(),
                subprogram.role,
                subprogram.symbol,
                new FunctionTypeExpr(
                    subprogram.parameters
                        .stream()
                        .map(p -> (Parameter) p.accept(this))
                        .toList(),
                    returnTypeExpr,
                    subprogram.owner
                ),
                FunctionDecl.Visibility.PUBLIC,
                subprogram.getOverridability(),
                FunctionDecl.Staticness.NON_STATIC
            );
        }

        @Override
        public EnumerationDecl visit(EnumType enumType) {
            return new EnumerationDecl(
                enumType.getProxyFullyQualifiedName(),
                enumType.getDoc(),
                enumType.items
                    .stream()
                    .map(lit -> (EnumItem) lit.accept(this))
                    .toList()
            );
        }

        @Override
        public Parameter visit(SubpParam subpParam) {
            return makeParameter(
                subpParam.name,
                subpParam.getType(),
                subpParam.isOutMode(),
                subpParam.transfer
            );
        }

        @Override
        public EnumItem visit(EnumLiteral enumLiteral) {
            return new EnumItem(enumLiteral.name, enumLiteral.value, enumLiteral.getDoc());
        }

        /**
         * Return the vtable for the given class declaration.
         *
         * <p>Any type that is inheritable or virtual should have a vtable, and if a type is sealed
         * or final, then the `null` list is returned. If a type is not inheritable and not final,
         * it will still have a vtable, although empty. Minimal vtables always have some function
         * pointers for freeing and cloning shadow objects.
         */
        private List<VTableEntry> makeVtable(Record classDecl) {
            // Only tagged types can have a vtable.
            if (!getInheritability(classDecl).isShadowable()) return null;
            if (
                getInheritability(classDecl) == Inheritability.VIRTUAL
                && !classDecl.isShadowable(api)
            ) return List.of();
            List<VTableEntry> entries = new ArrayList<>();
            for (var m : classDecl.getAllMethods()) {
                BaseTypeDecl returnType = m.getReturnType();
                TypeExpr returnTypeExpr = AdaAPI.makeTypeExpr(returnType);
                if (!returnType.isNone() && returnType.pIsClasswide()) returnTypeExpr =
                    returnTypeExpr.makePointer(false, true);
                Name name = m.name;
                entries.add(
                    new VTableEntry(
                        name,
                        new FunctionTypeExpr(
                            m.parameters
                                .stream()
                                .map(p -> (Parameter) p.accept(this))
                                .toList(),
                            returnTypeExpr,
                            m.owner
                        )
                    )
                );
            }
            return entries;
        }

        @Override
        public ClassDecl visit(Record rec) {
            declarations.addAll(rec.getAllocFunctions());
            declarations.add(rec.getFreeFunction());
            if (!rec.isLimited()) {
                declarations.add(rec.getCopyFunction());
                if (!rec.isAbstract()) declarations.add(rec.getCloneFunction());
            }
            declarations.addAll(rec.getGettersAndSetters());
            if (rec.isShadowable(api)) {
                declarations.addAll(rec.getShadowAllocFunctions());
                if (!rec.isLimited()) declarations.add(rec.getShadowCloneFunction());
            }
            if (
                rec.getTypeDef() instanceof Libadalang.RecordTypeDef
                || rec.getTypeDef() instanceof Libadalang.PrivateTypeDef
                || rec.getTypeDef() instanceof Libadalang.DerivedTypeDef
            ) {
                FullyQualifiedName parentType = rec.parent == null
                    ? null
                    : rec.parent.getProxyFullyQualifiedName();
                return new ClassDecl(
                    rec.getProxyFullyQualifiedName(),
                    rec.getDoc(),
                    parentType,
                    8,
                    getInheritability(rec),
                    rec
                        .getComponentsAndDiscriminants()
                        .stream()
                        .map(c -> (Field) c.accept(this))
                        .toList(),
                    makeVtable(rec),
                    rec.getIdentificatorSymbol(api),
                    rec.getId(api),
                    rec.getOwnerSetterSymbol(api),
                    rec.getBackRefUpdaterSymbol(api)
                );
            }
            throw new UnsupportedOperationException(
                "Unsupported Ada type:" + rec.getTypeDef().getImage()
            );
        }

        @Override
        public Field visit(Component component) {
            return new Field(
                component.name,
                component.getDoc(),
                AdaAPI.makeTypeExpr(component.getType())
            );
        }

        @Override
        public ProxyObject visit(Array array) {
            // Nothing to do
            return null;
        }

        @Override
        public ProxyObject visit(AdaException adaException) {
            declarations.addAll(adaException.getAllocFunctions());
            return new ExceptionDecl(
                adaException.getProxyFullyQualifiedName(),
                adaException.getDoc(),
                adaException.getValue()
            );
        }

        @Override
        public ProxyObject visit(GlobalVariable globalVariable) {
            declarations.add(globalVariable.getGetter());
            Optional.ofNullable(globalVariable.getSetter()).ifPresent(d -> declarations.add(d));
            return null;
        }

        @Override
        public ProxyObject visit(Subtype subtype) {
            // Nothing to do
            return null;
        }

        @Override
        public ProxyObject visit(Callback callback) {
            // Nothing to do
            return null;
        }
    }

    public static Proxy translate(AdaProxy proxy, AdaAPI api) {
        Visitor visitor = new Visitor(api);
        return visitor.visit(proxy);
    }
}
